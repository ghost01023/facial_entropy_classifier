use image::{imageops::FilterType, DynamicImage, GenericImageView, RgbImage};
use ndarray::{Array2, ArrayD};
use ndarray_npy::{NpzReader, NpzWriter};
use ort::{
    environment::Environment,
    ep::{self, ExecutionProvider},
    session::{Session, SessionOutputs},
    value::Tensor,
};
use std::{
    collections::HashMap,
    fs::{self, File, OpenOptions},
    io::{self, Read},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{SystemTime, UNIX_EPOCH},
};
use thiserror::Error;
use zip::ZipArchive;

const MODEL_URL: &str =
    "https://github.com/deepinsight/insightface/releases/download/model-zoo/buffalo_l.zip";
const INPUT_SIZE: usize = 640;
const EMBEDDING_SIZE: usize = 512;
const MAX_EMBEDDINGS: usize = 10;
const MAX_CENTROIDS: usize = 3;
const MATCH_THRESHOLD: f32 = 0.4;
const DIVERSITY_THRESHOLD: f32 = 0.85;

#[derive(Debug, Error)]
pub enum FaceEngineError {
    #[error("I/O error: {0}")]
    Io(#[from] io::Error),
    #[error("image error: {0}")]
    Image(#[from] image::ImageError),
    #[error("ONNX Runtime error: {0}")]
    Ort(#[from] ort::Error),
    #[error("model archive error: {0}")]
    Zip(#[from] zip::result::ZipError),
    #[error("face database error: {0}")]
    Database(String),
    #[error("model initialization failed: {0}")]
    Model(String),
    #[error("FFmpeg error: {0}")]
    Ffmpeg(String),
    #[error("no face was detected in {0}")]
    NoFace(String),
}

pub struct FaceEngine {
    _environment: Environment,
    detector: Session,
    recognizer: Session,
    embeddings: HashMap<u32, Vec<Vec<f32>>>,
    database_path: PathBuf,
}

impl FaceEngine {
    pub fn new() -> Result<Self, FaceEngineError> {
        let cache_dir = cache_directory()?;
        fs::create_dir_all(&cache_dir)?;
        let model_dir = ensure_models(&cache_dir)?;
        let database_path = cache_dir.join("faces_db.npz");
        let mut embeddings = if database_path.exists() {
            load_database(&database_path)?
        } else {
            import_legacy_database()?
        };
        prune_all(&mut embeddings);

        let use_cuda = ep::CUDA::is_available().unwrap_or(false);
        let environment = if use_cuda {
            eprintln!("FaceEngine: initializing with CUDA execution provider");
            ort::init()
                .with_name("criminal-face-recog")
                .with_telemetry(false)
                .with_execution_providers([ep::CUDA::default().build().error_on_failure()])
                .build()?
        } else {
            eprintln!("FaceEngine: CUDA unavailable, falling back to CPU execution provider");
            ort::init()
                .with_name("criminal-face-recog")
                .with_telemetry(false)
                .build()?
        };
        let detector = Session::builder(&environment)?
            .commit_from_file(model_dir.join("det_10g.onnx"))?;
        let recognizer = Session::builder(&environment)?
            .commit_from_file(model_dir.join("w600k_r50.onnx"))?;

        let engine = Self {
            _environment: environment,
            detector,
            recognizer,
            embeddings,
            database_path,
        };
        if !engine.database_path.exists() && !engine.embeddings.is_empty() {
            engine.save_database()?;
        }
        Ok(engine)
    }

    pub fn add_person(
        &mut self,
        person_id: u32,
        image_path: &Path,
    ) -> Result<(), FaceEngineError> {
        let image = image::open(image_path)?;
        let faces = self.infer_faces(&image)?;
        let Some((_, embedding)) = faces.into_iter().max_by(|a, b| a.0.total_cmp(&b.0)) else {
            return Err(FaceEngineError::NoFace(
                image_path.display().to_string(),
            ));
        };

        let person_embeddings = self.embeddings.entry(person_id).or_default();
        person_embeddings.push(embedding);
        prune_embeddings(person_embeddings);
        self.save_database()
    }

    pub fn identify_image(
        &mut self,
        image_path: &Path,
    ) -> Result<Option<(u32, f32)>, FaceEngineError> {
        let image = image::open(image_path)?;
        let faces = self.infer_faces(&image)?;
        let Some((_, embedding)) = faces.into_iter().max_by(|a, b| a.0.total_cmp(&b.0)) else {
            return Ok(None);
        };
        Ok(self.best_match(&embedding, MATCH_THRESHOLD, false))
    }

    pub fn identify_video(
        &mut self,
        video_path: &Path,
    ) -> Result<Option<(u32, f32)>, FaceEngineError> {
        let (width, height) = probe_video_dimensions(video_path)?;
        let frame_size = (width as usize)
            .checked_mul(height as usize)
            .and_then(|pixels| pixels.checked_mul(3))
            .ok_or_else(|| FaceEngineError::Ffmpeg("video frame is too large".to_string()))?;
        let mut child = Command::new("ffmpeg")
            .arg("-v")
            .arg("error")
            .arg("-noautorotate")
            .arg("-i")
            .arg(video_path)
            .arg("-vf")
            .arg(r"select=not(mod(n\,5))")
            .arg("-fps_mode")
            .arg("passthrough")
            .arg("-frames:v")
            .arg("300")
            .arg("-f")
            .arg("rawvideo")
            .arg("-pix_fmt")
            .arg("rgb24")
            .arg("pipe:1")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|error| FaceEngineError::Ffmpeg(format!("could not start ffmpeg: {error}")))?;
        let mut stdout = child.stdout.take().ok_or_else(|| {
            FaceEngineError::Ffmpeg("ffmpeg did not provide a frame stream".to_string())
        })?;
        let mut stderr = child.stderr.take();
        let mut matches: HashMap<u32, Vec<f32>> = HashMap::new();
        let mut processed_frames = 0;
        let mut frame_bytes = vec![0u8; frame_size];
        loop {
            match stdout.read(&mut frame_bytes[..1]) {
                Ok(0) => break,
                Ok(_) => {}
                Err(error) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(FaceEngineError::Io(error));
                }
            }
            if let Err(error) = stdout.read_exact(&mut frame_bytes[1..]) {
                let _ = child.kill();
                let _ = child.wait();
                let detail = stderr
                    .take()
                    .and_then(|mut s| {
                        let mut buf = String::new();
                        s.read_to_string(&mut buf).ok().map(|_| buf)
                    })
                    .unwrap_or_default();
                let msg = if detail.trim().is_empty() {
                    format!("ffmpeg returned an incomplete video frame: {error}")
                } else {
                    format!("ffmpeg frame error: {} ({error})", detail.trim())
                };
                return Err(FaceEngineError::Ffmpeg(msg));
            }
            processed_frames += 1;
            let frame = RgbImage::from_raw(width, height, std::mem::take(&mut frame_bytes))
                .ok_or_else(|| {
                    FaceEngineError::Ffmpeg("decoded frame has invalid RGB dimensions".to_string())
                })?;
            let frame = DynamicImage::ImageRgb8(frame);
            for (_, embedding) in self.infer_faces(&frame)? {
                if let Some((person_id, score)) =
                    self.best_match(&embedding, MATCH_THRESHOLD, true)
                {
                    matches.entry(person_id).or_default().push(score);
                }
            }
            frame_bytes = frame.into_rgb8().into_raw();
            if let Some((person_id, score)) = strong_video_match(&matches) {
                drop(stdout);
                let _ = child.kill();
                let _ = child.wait();
                return Ok(Some((person_id, score)));
            }
        }

        drop(stdout);
        let status = child.wait()?;
        if !status.success() {
            let detail = stderr
                .take()
                .and_then(|mut s| {
                    let mut buf = String::new();
                    s.read_to_string(&mut buf).ok().map(|_| buf)
                })
                .unwrap_or_default();
            let msg = if detail.trim().is_empty() {
                format!("ffmpeg exited unsuccessfully with status {status}")
            } else {
                format!("ffmpeg failed ({status}): {}", detail.trim())
            };
            return Err(FaceEngineError::Ffmpeg(msg));
        }
        if processed_frames == 0 {
            return Err(FaceEngineError::Ffmpeg(
                "video contains no frames at the configured sample interval".to_string(),
            ));
        }
        Ok(best_video_match(&matches))
    }

    fn infer_faces(&mut self, image: &DynamicImage) -> Result<Vec<(f32, Vec<f32>)>, FaceEngineError> {
        let detections = self.detect(image)?;
        let mut results = Vec::with_capacity(detections.len());
        for detection in detections {
            let aligned = align_face(image, &detection.landmarks);
            let embedding = self.recognize(&aligned)?;
            results.push((detection.score, embedding));
        }
        Ok(results)
    }

    fn detect(&mut self, image: &DynamicImage) -> Result<Vec<Detection>, FaceEngineError> {
        let (width, height) = image.dimensions();
        if width == 0 || height == 0 {
            return Ok(Vec::new());
        }
        let scale = (INPUT_SIZE as f32 / width as f32).min(INPUT_SIZE as f32 / height as f32);
        let resized_width = (width as f32 * scale) as u32;
        let resized_height = (height as f32 * scale) as u32;
        let resized = image
            .resize_exact(resized_width, resized_height, FilterType::Triangle)
            .to_rgb8();
        let mut input = vec![0.0f32; INPUT_SIZE * INPUT_SIZE * 3];
        for y in 0..resized_height as usize {
            for x in 0..resized_width as usize {
                let pixel = resized.get_pixel(x as u32, y as u32).0;
                for channel in 0..3 {
                    let index = channel * INPUT_SIZE * INPUT_SIZE + y * INPUT_SIZE + x;
                    input[index] = (pixel[channel] as f32 - 127.5) / 128.0;
                }
            }
        }

        let tensor = Tensor::from_array(([1usize, 3, INPUT_SIZE, INPUT_SIZE], input))?;
        let outputs = self.detector.run(ort::inputs![tensor])?;
        let mut candidates = Vec::new();
        for stride in [8usize, 16, 32] {
            let candidate_count = (INPUT_SIZE / stride) * (INPUT_SIZE / stride) * 2;
            let scores_index = output_by_width(&outputs, candidate_count, 1)?;
            let boxes_index = output_by_width(&outputs, candidate_count, 4)?;
            let landmarks_index = output_by_width(&outputs, candidate_count, 10)?;
            let scores = outputs[scores_index].try_extract_tensor::<f32>()?.1.to_vec();
            let boxes = outputs[boxes_index].try_extract_tensor::<f32>()?.1.to_vec();
            let landmarks = outputs[landmarks_index]
                .try_extract_tensor::<f32>()?
                .1
                .to_vec();

            for index in 0..candidate_count {
                let score = scores[index];
                if score < 0.5 {
                    continue;
                }
                let grid_x = (index / 2) % (INPUT_SIZE / stride);
                let grid_y = (index / 2) / (INPUT_SIZE / stride);
                let center_x = grid_x as f32 * stride as f32;
                let center_y = grid_y as f32 * stride as f32;
                let bbox = &boxes[index * 4..index * 4 + 4];
                let landmark = &landmarks[index * 10..index * 10 + 10];
                candidates.push(Detection {
                    score,
                    bbox: [
                        (center_x - bbox[0] * stride as f32) / scale,
                        (center_y - bbox[1] * stride as f32) / scale,
                        (center_x + bbox[2] * stride as f32) / scale,
                        (center_y + bbox[3] * stride as f32) / scale,
                    ],
                    landmarks: std::array::from_fn(|point| {
                        [
                            (center_x + landmark[point * 2] * stride as f32) / scale,
                            (center_y + landmark[point * 2 + 1] * stride as f32) / scale,
                        ]
                    }),
                });
            }
        }
        candidates.sort_by(|a, b| b.score.total_cmp(&a.score));
        Ok(non_max_suppression(candidates, 0.4))
    }

    fn recognize(&mut self, image: &RgbImage) -> Result<Vec<f32>, FaceEngineError> {
        let mut input = vec![0.0f32; 3 * 112 * 112];
        for (x, y, pixel) in image.enumerate_pixels() {
            for channel in 0..3 {
                let index = channel * 112 * 112 + y as usize * 112 + x as usize;
                input[index] = (pixel[channel] as f32 - 127.5) / 127.5;
            }
        }
        let tensor = Tensor::from_array(([1usize, 3, 112, 112], input))?;
        let outputs = self.recognizer.run(ort::inputs![tensor])?;
        let embedding = outputs[0].try_extract_tensor::<f32>()?.1;
        if embedding.len() != EMBEDDING_SIZE {
            return Err(FaceEngineError::Model(format!(
                "expected a {EMBEDDING_SIZE}-element ArcFace embedding, received {} values",
                embedding.len()
            )));
        }
        Ok(embedding.to_vec())
    }

    fn best_match(
        &self,
        embedding: &[f32],
        threshold: f32,
        inclusive: bool,
    ) -> Option<(u32, f32)> {
        let mut best = None;
        let mut best_score = threshold;
        for (&person_id, samples) in &self.embeddings {
            for representation in person_representations(samples) {
                let score = cosine_similarity(embedding, &representation);
                if if inclusive {
                    score >= best_score
                } else {
                    score > best_score
                } {
                    best = Some((person_id, score));
                    best_score = score;
                }
            }
        }
        best
    }

    fn save_database(&self) -> Result<(), FaceEngineError> {
        write_database(&self.database_path, &self.embeddings)
    }
}

#[derive(Clone, Debug)]
struct Detection {
    score: f32,
    bbox: [f32; 4],
    landmarks: [[f32; 2]; 5],
}

fn output_by_width<'a>(
    outputs: &'a SessionOutputs<'_>,
    candidate_count: usize,
    channels: usize,
) -> Result<usize, FaceEngineError> {
    outputs
        .iter()
        .enumerate()
        .find_map(|(index, (_, output))| {
            output
                .try_extract_tensor::<f32>()
                .map(|(shape, values)| {
                    (values.len() == candidate_count * channels
                        && shape.last().copied() == Some(channels as i64))
                    .then_some(index)
                })
                .ok()
                .flatten()
        })
        .ok_or_else(|| {
            FaceEngineError::Model(format!(
                "detector output with {candidate_count} candidates and {channels} channels is missing"
            ))
        })
}

fn non_max_suppression(mut detections: Vec<Detection>, threshold: f32) -> Vec<Detection> {
    detections.sort_by(|a, b| b.score.total_cmp(&a.score));
    let mut kept: Vec<Detection> = Vec::new();
    for candidate in detections {
        if kept
            .iter()
            .all(|selected| intersection_over_union(&candidate.bbox, &selected.bbox) <= threshold)
        {
            kept.push(candidate);
        }
    }
    kept
}

fn intersection_over_union(a: &[f32; 4], b: &[f32; 4]) -> f32 {
    let left = a[0].max(b[0]);
    let top = a[1].max(b[1]);
    let right = a[2].min(b[2]);
    let bottom = a[3].min(b[3]);
    let intersection = (right - left).max(0.0) * (bottom - top).max(0.0);
    let area_a = (a[2] - a[0]).max(0.0) * (a[3] - a[1]).max(0.0);
    let area_b = (b[2] - b[0]).max(0.0) * (b[3] - b[1]).max(0.0);
    intersection / (area_a + area_b - intersection).max(f32::EPSILON)
}

fn align_face(image: &DynamicImage, landmarks: &[[f32; 2]; 5]) -> RgbImage {
    let source = [
        [38.2946f32, 51.6963f32],
        [73.5318, 51.5014],
        [56.0252, 71.7366],
        [41.5493, 92.3655],
        [70.7299, 92.2041],
    ];
    let (a, b, tx, ty) = similarity_transform(landmarks, &source);
    let determinant = a * a + b * b;
    let source_image = image.to_rgb8();
    let mut aligned = RgbImage::new(112, 112);
    if determinant <= f32::EPSILON {
        return aligned;
    }
    for y in 0..112 {
        for x in 0..112 {
            let dx = x as f32 - tx;
            let dy = y as f32 - ty;
            let source_x = (a * dx + b * dy) / determinant;
            let source_y = (-b * dx + a * dy) / determinant;
            aligned.put_pixel(x, y, bilinear_sample(&source_image, source_x, source_y));
        }
    }
    aligned
}

fn similarity_transform(source: &[[f32; 2]; 5], target: &[[f32; 2]; 5]) -> (f32, f32, f32, f32) {
    let source_center = [
        source.iter().map(|p| p[0]).sum::<f32>() / 5.0,
        source.iter().map(|p| p[1]).sum::<f32>() / 5.0,
    ];
    let target_center = [
        target.iter().map(|p| p[0]).sum::<f32>() / 5.0,
        target.iter().map(|p| p[1]).sum::<f32>() / 5.0,
    ];
    let mut denominator = 0.0;
    let mut real = 0.0;
    let mut imaginary = 0.0;
    for index in 0..5 {
        let sx = source[index][0] - source_center[0];
        let sy = source[index][1] - source_center[1];
        let tx = target[index][0] - target_center[0];
        let ty = target[index][1] - target_center[1];
        denominator += sx * sx + sy * sy;
        real += sx * tx + sy * ty;
        imaginary += sx * ty - sy * tx;
    }
    let a = real / denominator.max(f32::EPSILON);
    let b = imaginary / denominator.max(f32::EPSILON);
    (
        a,
        b,
        target_center[0] - a * source_center[0] + b * source_center[1],
        target_center[1] - b * source_center[0] - a * source_center[1],
    )
}

fn bilinear_sample(image: &RgbImage, x: f32, y: f32) -> image::Rgb<u8> {
    if x < 0.0 || y < 0.0 || x >= image.width() as f32 || y >= image.height() as f32 {
        return image::Rgb([0, 0, 0]);
    }
    let x0 = x.floor() as u32;
    let y0 = y.floor() as u32;
    let x1 = (x0 + 1).min(image.width() - 1);
    let y1 = (y0 + 1).min(image.height() - 1);
    let dx = x - x0 as f32;
    let dy = y - y0 as f32;
    let p00 = image.get_pixel(x0, y0).0;
    let p10 = image.get_pixel(x1, y0).0;
    let p01 = image.get_pixel(x0, y1).0;
    let p11 = image.get_pixel(x1, y1).0;
    image::Rgb(std::array::from_fn(|channel| {
        let top = p00[channel] as f32 * (1.0 - dx) + p10[channel] as f32 * dx;
        let bottom = p01[channel] as f32 * (1.0 - dx) + p11[channel] as f32 * dx;
        (top * (1.0 - dy) + bottom * dy).round() as u8
    }))
}

fn cosine_similarity(a: &[f32], b: &[f32]) -> f32 {
    if a.len() != b.len() || a.is_empty() {
        return 0.0;
    }
    let dot = a.iter().zip(b).map(|(x, y)| x * y).sum::<f32>();
    let norm_a = a.iter().map(|x| x * x).sum::<f32>().sqrt();
    let norm_b = b.iter().map(|x| x * x).sum::<f32>().sqrt();
    dot / (norm_a * norm_b).max(f32::EPSILON)
}

fn prune_embeddings(embeddings: &mut Vec<Vec<f32>>) {
    if embeddings.len() <= MAX_EMBEDDINGS {
        return;
    }
    let mut selected = vec![embeddings[0].clone()];
    for embedding in embeddings.iter().skip(1) {
        let max_similarity = selected
            .iter()
            .map(|existing| cosine_similarity(embedding, existing))
            .fold(f32::NEG_INFINITY, f32::max);
        if max_similarity < DIVERSITY_THRESHOLD {
            selected.push(embedding.clone());
        }
        if selected.len() >= MAX_EMBEDDINGS {
            break;
        }
    }
    *embeddings = selected;
}

fn prune_all(embeddings: &mut HashMap<u32, Vec<Vec<f32>>>) {
    for person_embeddings in embeddings.values_mut() {
        prune_embeddings(person_embeddings);
    }
}

fn person_representations(embeddings: &[Vec<f32>]) -> Vec<Vec<f32>> {
    if embeddings.is_empty() {
        return Vec::new();
    }
    if embeddings.len() == 1 {
        return vec![embeddings[0].clone()];
    }
    if embeddings.len() < MAX_CENTROIDS {
        return vec![mean_vector(embeddings)];
    }

    let k = MAX_CENTROIDS.min(embeddings.len());
    let mut centroids = vec![embeddings[0].clone()];
    while centroids.len() < k {
        let next = embeddings
            .iter()
            .max_by(|a, b| {
                let dist_a = centroids
                    .iter()
                    .map(|center| 1.0 - cosine_similarity(a, center))
                    .fold(f32::INFINITY, f32::min);
                let dist_b = centroids
                    .iter()
                    .map(|center| 1.0 - cosine_similarity(b, center))
                    .fold(f32::INFINITY, f32::min);
                dist_a.total_cmp(&dist_b)
            })
            .expect("non-empty embeddings")
            .clone();
        centroids.push(next);
    }

    for _ in 0..50 {
        let mut sums = vec![vec![0.0; EMBEDDING_SIZE]; k];
        let mut counts = vec![0usize; k];
        for embedding in embeddings {
            let nearest = centroids
                .iter()
                .enumerate()
                .max_by(|(_, a), (_, b)| {
                    cosine_similarity(embedding, a).total_cmp(&cosine_similarity(embedding, b))
                })
                .map(|(index, _)| index)
                .unwrap_or(0);
            for (sum, value) in sums[nearest].iter_mut().zip(embedding) {
                *sum += value;
            }
            counts[nearest] += 1;
        }
        let mut changed = false;
        for index in 0..k {
            if counts[index] > 0 {
                for value in &mut sums[index] {
                    *value /= counts[index] as f32;
                }
                if cosine_similarity(&centroids[index], &sums[index]) < 0.99999 {
                    changed = true;
                }
                centroids[index] = sums[index].clone();
            }
        }
        if !changed {
            break;
        }
    }
    centroids
}

fn mean_vector(embeddings: &[Vec<f32>]) -> Vec<f32> {
    let mut mean = vec![0.0f32; embeddings[0].len()];
    for embedding in embeddings {
        for (sum, value) in mean.iter_mut().zip(embedding) {
            *sum += value / embeddings.len() as f32;
        }
    }
    mean
}

fn strong_video_match(matches: &HashMap<u32, Vec<f32>>) -> Option<(u32, f32)> {
    matches.iter().find_map(|(&person_id, scores)| {
        let mean = scores.iter().sum::<f32>() / scores.len() as f32;
        (scores.len() >= 5 && mean > 0.6).then_some((person_id, mean))
    })
}

fn best_video_match(matches: &HashMap<u32, Vec<f32>>) -> Option<(u32, f32)> {
    matches
        .iter()
        .map(|(&person_id, scores)| {
            (
                person_id,
                scores.iter().sum::<f32>() / scores.len() as f32,
            )
        })
        .max_by(|a, b| a.1.total_cmp(&b.1))
}

fn probe_video_dimensions(video_path: &Path) -> Result<(u32, u32), FaceEngineError> {
    let output = Command::new("ffprobe")
        .arg("-v")
        .arg("error")
        .arg("-select_streams")
        .arg("v:0")
        .arg("-show_entries")
        .arg("stream=width,height")
        .arg("-of")
        .arg("csv=s=x:p=0")
        .arg(video_path)
        .output()
        .map_err(|error| {
            FaceEngineError::Ffmpeg(format!("could not start ffprobe: {error}"))
        })?;
    if !output.status.success() {
        return Err(FaceEngineError::Ffmpeg(format!(
            "ffprobe failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        )));
    }
    let dimensions = String::from_utf8(output.stdout)
        .map_err(|error| FaceEngineError::Ffmpeg(error.to_string()))?;
    let (width, height) = dimensions
        .trim()
        .split_once('x')
        .ok_or_else(|| FaceEngineError::Ffmpeg("video dimensions are unavailable".to_string()))?;
    let width = width
        .parse::<u32>()
        .map_err(|error| FaceEngineError::Ffmpeg(error.to_string()))?;
    let height = height
        .parse::<u32>()
        .map_err(|error| FaceEngineError::Ffmpeg(error.to_string()))?;
    if width == 0 || height == 0 || width > 16_384 || height > 16_384 {
        return Err(FaceEngineError::Ffmpeg(format!(
            "video dimensions are invalid or too large: {width}x{height}"
        )));
    }
    Ok((width, height))
}

fn cache_directory() -> Result<PathBuf, FaceEngineError> {
    if let Some(cache) = std::env::var_os("XDG_CACHE_HOME") {
        return Ok(PathBuf::from(cache).join("criminal-face-recog"));
    }
    let home = std::env::var_os("HOME")
        .ok_or_else(|| FaceEngineError::Model("HOME is not set".to_string()))?;
    Ok(PathBuf::from(home)
        .join(".cache")
        .join("criminal-face-recog"))
}

fn ensure_models(cache_dir: &Path) -> Result<PathBuf, FaceEngineError> {
    let model_dir = cache_dir.join("models").join("buffalo_l");
    let detector = model_dir.join("det_10g.onnx");
    let recognizer = model_dir.join("w600k_r50.onnx");
    if detector.is_file() && recognizer.is_file() {
        return Ok(model_dir);
    }

    let models_dir = cache_dir.join("models");
    fs::create_dir_all(&models_dir)?;
    let archive_path = models_dir.join(format!("buffalo_l.{}.zip.part", std::process::id()));
    let response = ureq::get(MODEL_URL)
        .call()
        .map_err(|error| FaceEngineError::Model(format!("model download failed: {error}")))?;
    let mut reader = response.into_body().into_reader();
    let mut archive_file = File::create(&archive_path)?;
    io::copy(&mut reader, &mut archive_file)?;
    archive_file.sync_all()?;
    drop(archive_file);

    let temp_dir = models_dir.join(format!("buffalo_l.{}.tmp", std::process::id()));
    if temp_dir.exists() {
        fs::remove_dir_all(&temp_dir)?;
    }
    fs::create_dir_all(&temp_dir)?;
    let extraction = extract_model_archive(&archive_path, &temp_dir);
    let _ = fs::remove_file(&archive_path);
    extraction?;

    let extracted_model_dir = find_model_directory(&temp_dir)?;
    if model_dir.exists() {
        fs::remove_dir_all(&model_dir)?;
    }
    fs::rename(extracted_model_dir, &model_dir)?;
    if temp_dir.exists() {
        fs::remove_dir_all(&temp_dir)?;
    }
    if !detector.is_file() || !recognizer.is_file() {
        return Err(FaceEngineError::Model(
            "downloaded buffalo_l package does not contain det_10g.onnx and w600k_r50.onnx"
                .to_string(),
        ));
    }
    Ok(model_dir)
}

fn extract_model_archive(archive_path: &Path, destination: &Path) -> Result<(), FaceEngineError> {
    let archive_file = File::open(archive_path)?;
    let mut archive = ZipArchive::new(archive_file)?;
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index)?;
        let Some(relative_path) = entry.enclosed_name() else {
            return Err(FaceEngineError::Model(format!(
                "model archive contains an unsafe path: {}",
                entry.name()
            )));
        };
        let out_path = destination.join(relative_path);
        if entry.is_dir() {
            fs::create_dir_all(&out_path)?;
            continue;
        }
        if entry.unix_mode().is_some_and(|mode| mode & 0o170000 == 0o120000) {
            return Err(FaceEngineError::Model(
                "model archive contains a symbolic link".to_string(),
            ));
        }
        if let Some(parent) = out_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut output = File::create(out_path)?;
        io::copy(&mut entry, &mut output)?;
        output.sync_all()?;
    }
    Ok(())
}

fn find_model_directory(root: &Path) -> Result<PathBuf, FaceEngineError> {
    for entry in fs::read_dir(root)? {
        let path = entry?.path();
        if path.is_dir()
            && path.join("det_10g.onnx").is_file()
            && path.join("w600k_r50.onnx").is_file()
        {
            return Ok(path);
        }
    }
    if root.join("det_10g.onnx").is_file() && root.join("w600k_r50.onnx").is_file() {
        return Ok(root.to_path_buf());
    }
    Err(FaceEngineError::Model(
        "buffalo_l archive did not include expected detector and recognition models".to_string(),
    ))
}

fn load_database(path: &Path) -> Result<HashMap<u32, Vec<Vec<f32>>>, FaceEngineError> {
    let file = File::open(path)?;
    let mut archive = NpzReader::new(file)
        .map_err(|error| FaceEngineError::Database(format!("invalid NPZ archive: {error}")))?;
    let names = archive
        .names()
        .map_err(|error| FaceEngineError::Database(format!("invalid NPZ names: {error}")))?;
    let mut embeddings = HashMap::new();
    for name in names {
        let person_id = name.parse::<u32>().map_err(|_| {
            FaceEngineError::Database(format!(
                "NPZ key '{name}' is not a numeric criminal ID"
            ))
        })?;
        let array: ArrayD<f32> = archive.by_name(&name).map_err(|error| {
            FaceEngineError::Database(format!(
                "face embeddings for criminal {person_id} are not a supported float32 array: {error}"
            ))
        })?;
        let shape = array.shape();
        let rows = match shape {
            [dimensions] if *dimensions == EMBEDDING_SIZE => 1,
            [rows, dimensions] if *dimensions == EMBEDDING_SIZE => *rows,
            _ => {
                return Err(FaceEngineError::Database(format!(
                    "criminal {person_id} has incompatible embedding shape {shape:?}; expected 512 or N x 512"
                )));
            }
        };
        let values = array.iter().copied().collect::<Vec<_>>();
        let person_embeddings = values
            .chunks_exact(EMBEDDING_SIZE)
            .map(|row| row.to_vec())
            .collect::<Vec<_>>();
        if person_embeddings.len() != rows {
            return Err(FaceEngineError::Database(format!(
                "criminal {person_id} has a malformed embedding matrix"
            )));
        }
        embeddings.insert(person_id, person_embeddings);
    }
    Ok(embeddings)
}

fn import_legacy_database() -> Result<HashMap<u32, Vec<Vec<f32>>>, FaceEngineError> {
    let legacy_path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../model_engine/faces_db.npz");
    if legacy_path.is_file() {
        return load_database(&legacy_path);
    }
    Ok(HashMap::new())
}

fn write_database(
    path: &Path,
    embeddings: &HashMap<u32, Vec<Vec<f32>>>,
) -> Result<(), FaceEngineError> {
    let parent = path.parent().ok_or_else(|| {
        FaceEngineError::Database("face database path has no parent directory".to_string())
    })?;
    fs::create_dir_all(parent)?;
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| FaceEngineError::Database(error.to_string()))?
        .as_nanos();
    let temp_path = path.with_extension(format!("npz.{}.{}.tmp", std::process::id(), timestamp));
    let file = OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&temp_path)?;
    let mut writer = NpzWriter::new_compressed(file);
    let result = (|| {
        for (&person_id, samples) in embeddings {
            let flat = samples.iter().flatten().copied().collect::<Vec<_>>();
            let array = Array2::from_shape_vec((samples.len(), EMBEDDING_SIZE), flat)
                .map_err(|error| FaceEngineError::Database(error.to_string()))?;
            writer
                .add_array(person_id.to_string(), &array)
                .map_err(|error| FaceEngineError::Database(error.to_string()))?;
        }
        let file = writer
            .finish()
            .map_err(|error| FaceEngineError::Database(error.to_string()))?;
        file.sync_all()?;
        fs::rename(&temp_path, path)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(temp_path);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cosine_similarity_handles_identical_and_orthogonal_vectors() {
        assert!((cosine_similarity(&[1.0, 0.0], &[1.0, 0.0]) - 1.0).abs() < 1e-6);
        assert!(cosine_similarity(&[1.0, 0.0], &[0.0, 1.0]).abs() < 1e-6);
    }

    #[test]
    fn pruning_keeps_diverse_embeddings_and_respects_the_cap() {
        let mut embeddings = (0..12)
            .map(|index| {
                let angle = index as f32 * 0.5;
                vec![angle.cos(), angle.sin()]
            })
            .collect::<Vec<_>>();
        prune_embeddings(&mut embeddings);
        assert!(embeddings.len() <= MAX_EMBEDDINGS);
        assert!(embeddings.len() > 1);
        for pair in embeddings.windows(2) {
            assert!(cosine_similarity(&pair[0], &pair[1]) < DIVERSITY_THRESHOLD);
        }
    }

    #[test]
    fn representations_average_small_sets_and_cluster_larger_sets() {
        let two = vec![vec![1.0, 0.0], vec![0.0, 1.0]];
        let mean = person_representations(&two);
        assert_eq!(mean.len(), 1);
        assert_eq!(mean[0], vec![0.5, 0.5]);

        let three = vec![
            vec![1.0, 0.0],
            vec![0.0, 1.0],
            vec![-1.0, 0.0],
        ];
        assert_eq!(person_representations(&three).len(), MAX_CENTROIDS);
    }

    #[test]
    fn nms_removes_overlapping_lower_scored_faces() {
        let detections = vec![
            Detection {
                score: 0.9,
                bbox: [0.0, 0.0, 10.0, 10.0],
                landmarks: [[0.0; 2]; 5],
            },
            Detection {
                score: 0.8,
                bbox: [1.0, 1.0, 11.0, 11.0],
                landmarks: [[0.0; 2]; 5],
            },
        ];
        assert_eq!(non_max_suppression(detections, 0.4).len(), 1);
    }
}
