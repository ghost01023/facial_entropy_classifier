use crate::entities::{criminal, criminal_photo, detective};
use chrono::Utc;
use sea_orm::*;
use std::sync::Arc;
use std::time::Duration;

#[derive(Debug, Clone, Default)]
pub struct NewCriminalData {
    pub name: String,
    pub fathers_name: Option<String>,
    pub arrested_location: Option<String>,
    pub no_of_crimes: u32,
    pub charge: Option<String>,
    pub sex: Option<String>,
    pub age: Option<u8>,
    pub race: Option<String>,
    pub height_cm: Option<u16>,
    pub weight_kg: Option<u16>,
    pub eyes: Option<String>,
    pub hair: Option<String>,
    pub complexion: Option<String>,
    pub description: Option<String>,
    pub case_number: Option<String>,
    pub officer_assigned: Option<String>,
}

#[derive(Debug, Clone)]
pub struct CriminalDB {
    pub connection: Arc<DatabaseConnection>,
}

impl CriminalDB {
    pub async fn new(db_url: &str) -> Result<Self, DbErr> {
        println!("Attempting to connect to DB");

        // 1. Ensure the target database exists if the user has CREATE DATABASE privileges
        if let Some((server_url, db_name)) = split_db_url(db_url) {
            let mut boot_opt = ConnectOptions::new(server_url);
            boot_opt
                .max_connections(2)
                .connect_timeout(Duration::from_secs(10))
                .sqlx_logging(false);
            if let Ok(server_conn) = Database::connect(boot_opt).await {
                let create_db_sql = format!(
                    "CREATE DATABASE IF NOT EXISTS `{db_name}` CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;"
                );
                let _ = server_conn.execute_unprepared(&create_db_sql).await;
            }
        }

        // 2. Connect to the target database
        let mut opt = ConnectOptions::new(db_url.to_owned());
        opt.max_connections(10)
            .min_connections(2)
            .connect_timeout(Duration::from_secs(10))
            .idle_timeout(Duration::from_secs(300))
            .sqlx_logging(true);

        let connection = Database::connect(opt).await.map_err(|err| {
            eprintln!("Database connection failed: {err}");
            err
        })?;

        // 3. Ensure tables and seed data exist
        bootstrap_schema(&connection).await?;

        println!("Database connection established");

        Ok(Self {
            connection: Arc::new(connection),
        })
    }

    pub async fn add_criminal(&self, data: NewCriminalData) -> Result<u32, DbErr> {
        let new_criminal = criminal::ActiveModel {
            name: Set(data.name),
            fathers_name: Set(data.fathers_name),
            arrested_location: Set(data.arrested_location),
            no_of_crimes: Set(data.no_of_crimes),
            date_of_arrest: Set(Utc::now()),
            charge: Set(data.charge),
            sex: Set(data.sex),
            age: Set(data.age),
            race: Set(data.race),
            height_cm: Set(data.height_cm),
            weight_kg: Set(data.weight_kg),
            eyes: Set(data.eyes),
            hair: Set(data.hair),
            complexion: Set(data.complexion),
            description: Set(data.description),
            case_number: Set(data.case_number),
            officer_assigned: Set(data.officer_assigned),
            ..Default::default()
        };

        let result = criminal::Entity::insert(new_criminal)
            .exec(self.connection.as_ref())
            .await?;

        Ok(result.last_insert_id)
    }

    pub async fn get_criminal(&self, id: u32) -> Result<Option<criminal::Model>, DbErr> {
        criminal::Entity::find()
            .filter(criminal::Column::CriminalId.eq(id))
            .one(self.connection.as_ref())
            .await
    }

    pub async fn list_criminals(&self) -> Result<Vec<criminal::Model>, DbErr> {
        criminal::Entity::find()
            .order_by_desc(criminal::Column::CriminalId)
            .all(self.connection.as_ref())
            .await
    }

    pub async fn list_detectives(&self) -> Result<Vec<detective::Model>, DbErr> {
        detective::Entity::find()
            .order_by_asc(detective::Column::Name)
            .all(self.connection.as_ref())
            .await
    }

    pub async fn get_criminal_photos(
        &self,
        criminal_id: u32,
    ) -> Result<Vec<criminal_photo::Model>, DbErr> {
        criminal_photo::Entity::find()
            .filter(criminal_photo::Column::CriminalId.eq(criminal_id))
            .all(self.connection.as_ref())
            .await
    }

    pub async fn get_criminal_with_photos(
        &self,
        id: u32,
    ) -> Result<Option<(criminal::Model, Vec<criminal_photo::Model>)>, DbErr> {
        let criminal = match self.get_criminal(id).await? {
            Some(c) => c,
            None => return Ok(None),
        };

        let photos = self.get_criminal_photos(id).await?;
        Ok(Some((criminal, photos)))
    }

    pub async fn add_criminal_photo(
        &self,
        criminal_id: u32,
        photo_bytes: Vec<u8>,
    ) -> Result<u32, DbErr> {
        let new_photo = criminal_photo::ActiveModel {
            criminal_id: Set(criminal_id),
            photo: Set(photo_bytes),
            ..Default::default()
        };

        let result = criminal_photo::Entity::insert(new_photo)
            .exec(self.connection.as_ref())
            .await?;

        Ok(result.last_insert_id)
    }
}

fn split_db_url(db_url: &str) -> Option<(String, String)> {
    let (base, _query) = db_url.split_once('?').unwrap_or((db_url, ""));
    let slash_idx = base.rfind('/')?;
    let db_name = base[slash_idx + 1..].trim();
    if db_name.is_empty() || !db_name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return None;
    }
    let server_url = format!("{}/", &base[..slash_idx]);
    Some((server_url, db_name.to_string()))
}

async fn bootstrap_schema(conn: &DatabaseConnection) -> Result<(), DbErr> {
    conn.execute_unprepared(
        "CREATE TABLE IF NOT EXISTS criminals (
            criminal_id INT(10) UNSIGNED NOT NULL AUTO_INCREMENT,
            name VARCHAR(255) NOT NULL,
            fathers_name VARCHAR(255) DEFAULT NULL,
            date_of_arrest DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
            last_seen DATETIME DEFAULT NULL,
            no_of_crimes INT(10) UNSIGNED NOT NULL DEFAULT 1,
            arrested_location VARCHAR(255) DEFAULT NULL,
            charge VARCHAR(255) DEFAULT NULL,
            sex VARCHAR(32) DEFAULT NULL,
            age TINYINT UNSIGNED DEFAULT NULL,
            race VARCHAR(64) DEFAULT NULL,
            height_cm SMALLINT UNSIGNED DEFAULT NULL,
            weight_kg SMALLINT UNSIGNED DEFAULT NULL,
            eyes VARCHAR(64) DEFAULT NULL,
            hair VARCHAR(64) DEFAULT NULL,
            complexion VARCHAR(64) DEFAULT NULL,
            description TEXT DEFAULT NULL,
            case_number VARCHAR(64) DEFAULT NULL,
            officer_assigned VARCHAR(128) DEFAULT NULL,
            PRIMARY KEY (criminal_id)
        ) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;",
    )
    .await?;

    conn.execute_unprepared(
        "CREATE TABLE IF NOT EXISTS criminal_photos (
            photo_id INT(10) UNSIGNED NOT NULL AUTO_INCREMENT,
            criminal_id INT(10) UNSIGNED NOT NULL,
            photo LONGBLOB NOT NULL,
            PRIMARY KEY (photo_id),
            KEY criminal_id (criminal_id),
            CONSTRAINT fk_criminal_photos_criminals
                FOREIGN KEY (criminal_id)
                REFERENCES criminals (criminal_id)
                ON DELETE CASCADE
        ) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;",
    )
    .await?;

    conn.execute_unprepared(
        "CREATE TABLE IF NOT EXISTS detectives (
            detective_id INT(10) UNSIGNED NOT NULL AUTO_INCREMENT,
            name VARCHAR(128) NOT NULL,
            badge_number VARCHAR(32) NOT NULL UNIQUE,
            division VARCHAR(64) NOT NULL,
            PRIMARY KEY (detective_id)
        ) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;",
    )
    .await?;

    conn.execute_unprepared(
        "INSERT IGNORE INTO detectives (name, badge_number, division) VALUES
        ('Det. Marcus Vance', 'BD-1041', 'Homicide'),
        ('Det. Elena Rostova', 'BD-1042', 'Major Crimes'),
        ('Det. Arjun Mehta', 'BD-1043', 'Cyber & Biometrics'),
        ('Det. Hannah Lindqvist', 'BD-1044', 'Violent Crimes'),
        ('Det. Devon Brooks', 'BD-1045', 'Robbery & Assault'),
        ('Det. Mei-Ling Zhou', 'BD-1046', 'Forensic Intelligence'),
        ('Det. Carlos Morales', 'BD-1047', 'Narcotics'),
        ('Det. Priya Nair', 'BD-1048', 'Special Investigations'),
        ('Det. Owen Gallagher', 'BD-1049', 'Homicide'),
        ('Det. Nadia Haddad', 'BD-1050', 'Missing Persons'),
        ('Det. Takeshi Sato', 'BD-1051', 'Organized Crime'),
        ('Det. Claire Moreau', 'BD-1052', 'Financial Crimes'),
        ('Det. Samuel Okafor', 'BD-1053', 'Violent Crimes'),
        ('Det. Sofia Alvarez', 'BD-1054', 'Major Crimes'),
        ('Det. Liam Callahan', 'BD-1055', 'Burglary & Theft'),
        ('Det. Ananya Sharma', 'BD-1056', 'Cyber & Biometrics'),
        ('Det. Viktor Petrov', 'BD-1057', 'Organized Crime'),
        ('Det. Rachel Kim', 'BD-1058', 'Forensic Intelligence'),
        ('Det. Gabriel Santos', 'BD-1059', 'Homicide'),
        ('Det. Ingrid Solberg', 'BD-1060', 'Special Investigations'),
        ('Det. Malik Washington', 'BD-1061', 'Robbery & Assault'),
        ('Det. Tessa Kowalski', 'BD-1062', 'Cold Case Unit'),
        ('Det. Rohan Kulkarni', 'BD-1063', 'Major Crimes'),
        ('Det. Amara Diallo', 'BD-1064', 'Narcotics'),
        ('Det. Julian Mercer', 'BD-1065', 'Homicide'),
        ('Det. Farah Al-Mansoor', 'BD-1066', 'Violent Crimes'),
        ('Det. Derek Takahashi', 'BD-1067', 'Cyber & Biometrics'),
        ('Det. Beatrice Rossi', 'BD-1068', 'Cold Case Unit'),
        ('Det. Noah Zimmerman', 'BD-1069', 'Robbery & Assault'),
        ('Det. Kavya Reddy', 'BD-1070', 'Forensic Intelligence');",
    )
    .await?;

    Ok(())
}
