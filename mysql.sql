CREATE TABLE criminals (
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
) ENGINE=InnoDB
DEFAULT CHARSET=utf8mb4
COLLATE=utf8mb4_unicode_ci;

CREATE TABLE criminal_photos (
    photo_id INT(10) UNSIGNED NOT NULL AUTO_INCREMENT,
    criminal_id INT(10) UNSIGNED NOT NULL,
    photo LONGBLOB NOT NULL,
    PRIMARY KEY (photo_id),
    KEY criminal_id (criminal_id),
    CONSTRAINT fk_criminal_photos_criminals
        FOREIGN KEY (criminal_id)
        REFERENCES criminals (criminal_id)
        ON DELETE CASCADE
) ENGINE=InnoDB
DEFAULT CHARSET=utf8mb4
COLLATE=utf8mb4_unicode_ci;


CREATE TABLE detectives (
    detective_id INT(10) UNSIGNED NOT NULL AUTO_INCREMENT,
    name VARCHAR(128) NOT NULL,
    badge_number VARCHAR(32) NOT NULL UNIQUE,
    division VARCHAR(64) NOT NULL,
    PRIMARY KEY (detective_id)
) ENGINE=InnoDB
DEFAULT CHARSET=utf8mb4
COLLATE=utf8mb4_unicode_ci;

INSERT INTO detectives (name, badge_number, division) VALUES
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
('Det. Kavya Reddy', 'BD-1070', 'Forensic Intelligence');

DELIMITER $$

CREATE TRIGGER trg_criminals_before_insert
BEFORE INSERT ON criminals
FOR EACH ROW
BEGIN
    IF NEW.last_seen IS NULL THEN
        SET NEW.last_seen = NEW.date_of_arrest - INTERVAL 16 HOUR;
    END IF;
END$$

DELIMITER ;
