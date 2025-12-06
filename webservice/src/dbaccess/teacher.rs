use crate::errors::rError;
use crate::models::teacher::*;
use sqlx::postgres::PgPool;

pub async fn get_all_teachers_db(pool: &PgPool) -> Result<Vec<Teacher>, rError> {
    // Prepare SQL statement
    let teacher_rows =
        sqlx::query!("SELECT teacher_id, teacher_name, teacher_pic_url, teacher_profile FROM teachers")
            .fetch_all(pool)
            .await?;
    // Extract result

    let teachers: Vec<Teacher> = teacher_rows
        .iter()
        .map(|teacher_row| Teacher {
            teacher_id: teacher_row.teacher_id,
            teacher_name: teacher_row.teacher_name.clone(),
            teacher_pic_url: teacher_row.teacher_pic_url.clone(),
            teacher_profile: teacher_row.teacher_profile.clone(),
        })
        .collect();
    return match teachers.len() {
        0 => Err(rError::NotFound("No tutors found".into())),
        _ => Ok(teachers),
    }
}

//Return result

pub async fn get_teacher_details_db(pool: &PgPool, teacher_id: i32) -> Result<Teacher, rError> {
    // Prepare SQL statement
    let teacher_row = sqlx::query!(
        "SELECT teacher_id, teacher_name, teacher_pic_url, teacher_profile FROM teachers where teacher_id = $1 order by teacher_id desc",
        teacher_id
    )
    .fetch_one(pool)
    .await
    .map(|teacher_row| Teacher {
            teacher_id: teacher_row.teacher_id,
            teacher_name: teacher_row.teacher_name,
            teacher_pic_url: teacher_row.teacher_pic_url,
            teacher_profile: teacher_row.teacher_profile,
        }
    )
    .map_err(|_err| rError::NotFound("Teacher id not found".into()))?;

    return Ok(teacher_row);
}

pub async fn update_teacher_details_db(
    pool: &PgPool,
    teacher_id: i32,
    change_teacher: UpdateTeacher,
) -> Result<Teacher, rError> {
    // Retrieve current teacher record:
    let teacher_row = sqlx::query!(
        "SELECT teacher_id, teacher_name, teacher_pic_url, teacher_profile FROM teachers where teacher_id = $1",
        teacher_id
    )
    .fetch_one(pool)
    .await
    .map_err(|_err| rError::NotFound("Teacher id not found".into()))?;

    let new_teacher_record = Teacher {
        teacher_id: teacher_row.teacher_id,
        teacher_name: if let Some(name) = change_teacher.teacher_name {
            name
        } else {
            teacher_row.teacher_name
        },
        teacher_pic_url: if let Some(pic) = change_teacher.teacher_pic_url {
            pic
        } else {
            teacher_row.teacher_pic_url
        },
        teacher_profile: if let Some(profile) = change_teacher.teacher_profile {
            profile
        } else {
            teacher_row.teacher_profile
        },
    };

    // Prepare SQL statement
    let teacher_updated_row = sqlx::query!(
        "UPDATE teachers SET teacher_name = $1, 
        teacher_pic_url=$2, 
        teacher_profile=$3 
        where teacher_id = $4 
        returning teacher_id, teacher_name, teacher_pic_url, teacher_profile", 
        new_teacher_record.teacher_name, new_teacher_record.teacher_pic_url, new_teacher_record.teacher_profile, teacher_id
    )
    .fetch_one(pool)
    .await
    .map(|teacher_row| Teacher {
            teacher_id: teacher_row.teacher_id,
            teacher_name: teacher_row.teacher_name,
            teacher_pic_url: teacher_row.teacher_pic_url,
            teacher_profile: teacher_row.teacher_profile,
        }
    )
    .map_err(|_err| rError::NotFound("Teacher id not found".into()))?;
    
    return Ok(teacher_updated_row);
}

pub async fn post_new_teacher_db(pool: &PgPool, new_teacher: CreateTeacher) -> Result<Teacher, rError> {
    let teacher_row = sqlx::query!(
        "insert into teachers (teacher_name, teacher_pic_url, teacher_profile) 
        values ($1,$2,$3) 
        returning teacher_id, teacher_name, teacher_pic_url, teacher_profile", 
        new_teacher.teacher_name, new_teacher.teacher_pic_url, new_teacher.teacher_profile)
    .fetch_one(pool)
    .await?;

    //Retrieve result
    return Ok(Teacher {
        teacher_id: teacher_row.teacher_id,
        teacher_name: teacher_row.teacher_name,
        teacher_pic_url: teacher_row.teacher_pic_url,
        teacher_profile: teacher_row.teacher_profile,
    });
}

// Delete teacher
pub async fn delete_teacher_db(pool: &PgPool, teacher_id: i32) -> Result<String, rError> {
    // Prepare SQL statement
    let teacher_row = sqlx::query(&format!(
        "DELETE FROM teachers where teacher_id = {}",
        teacher_id
    ))
    .execute(pool)
    .await
    .map_err(|_err| rError::DBError("Unable to delete teacher ".into()))?;

    return Ok(format!("Deleted {:#?} record", teacher_row));
}