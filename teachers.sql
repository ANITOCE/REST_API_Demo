
/* Create tables. */
/* Note: Don't put a comma after last field */

create table teachers (
    teacher_id serial primary key,
    teacher_name varchar(200) not null,
    teacher_pic_url varchar(200) not null,
    teacher_profile varchar(2000) not null
);


/* Load seed data for testing */
insert into teachers(teacher_id, teacher_name, teacher_pic_url,teacher_profile)
values(1,'Merlene','http://s3.amazon.aws.com/pic1','Merlene is an experienced finance professional');

insert into teachers(teacher_id, teacher_name, teacher_pic_url,teacher_profile)
values(2,'Frank','http://s3.amazon.aws.com/pic2','Frank is an expert nuclear engineer');

insert into teachers(teacher_id, teacher_name, teacher_pic_url,teacher_profile)
values(3,'Bob','http://s3.amazon.aws.com/pic3','Bob has spent many years teaching ML to students and professionals alike');


SELECT setval('teachers_teacher_id_seq', (SELECT MAX(teacher_id) FROM teachers)+1);