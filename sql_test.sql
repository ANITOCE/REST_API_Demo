SELECT MAX(id) FROM courses;

SELECT setval('courses_id_seq', COALESCE(MAX(id), 0) + 1, false) FROM courses;

insert into courses (teacher_id, name, description, format, structure, duration, price, language, level) 
values (3, 'SQL test course', NULL, NULL, NULL, NULL, NULL, NULL, NULL); 