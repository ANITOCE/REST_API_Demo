
-- 在courses中添加字段

/*pub description: Option<String>,
    pub format: Option<String>,
    pub structure: Option<String>,
    pub duration: Option<String>,
    pub price: Option<i32>,
    pub language: Option<String>,
    pub level: Option<String>, */
ALTER TABLE courses
ADD COLUMN description TEXT,
ADD COLUMN format VARCHAR(100),
ADD COLUMN structure VARCHAR(100),
ADD COLUMN duration VARCHAR(50),
ADD COLUMN price INT,
ADD COLUMN language VARCHAR(50),
ADD COLUMN level VARCHAR(50);


