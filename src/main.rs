use std::io;
fn main() {
    //Калькулятор
    let mut num1 = String::new();
    let mut num2 = String::new();

    println!("enter your num1: ");
    io::stdin().read_line(&mut num1).expect("fail to read information");

    println!("enter your num2: ");
    io::stdin().read_line(&mut num2).expect("fail to read information");

    let data1: i16 = num1.trim().parse().expect("Please enter a valid number");
    let data2: u16 = num2.trim().parse().expect("Please enter a valid number");

    println!("Result 1: {}, Result 2: {}", data1, data2);

    let mut res: i16 = data1 + data2 as i16;

    println!("Result: {}", res);

    res += 1; 
    println!("Result: {}", res);

    // Передача владения

    let s1 = String::from("Hello world");
    let s2 = s1; // Владение передано s2, а старое значение было удалено
    // println!("{}", s1) выдаёт ошибку
    println!("{}", s2);

    // Ссылки в Расте

    let s3 = String::from("Hell nah");
    let len = calculate_lenght(&s3); //Заимствование по ссылке

    println!("Length of '{}' is {}", s3, len);

    // Изменяемое заимствование

     let mut g = String::from("Hello");
        change(&mut g);

        println!("{}", g);

    // let mut age:i16 = 455;
    // age = 25;
    // println!("my age is {}", age);
    // let mut num: f64 = 12.1;
   // num = 45.12;
    // println!("Number is {}", num);
    // let mut name = String::from("Denis");
    // println!("{}", name);
    // const USER_COUNT_SCORE: u16 = 16;
    // println!("userscore is {}", USER_COUNT_SCORE);
    // // tuple 
    // let mut user_alex: (i8, bool, f32, char) = (42, true, 1.86, 'R');
    // // user.4 = 26 это ошибка так как нет 5-ого элемента в кортеже
    // //Array
    // let mut nums: [i32; 5] = [1, 5, 6, 7, 3];
    // // nums[0] = 9;
    // println!("hello {}", nums[0]);
    // println!("info: {}", user_alex.1);
    // let mut user_data = String::new();
    // io::stdin().read_line(&mut user_data).expect("fail to read information");
    // println!("Result: {}", user_data)
}

fn calculate_lenght(s: &String) -> usize {
    s.len() // Не пишем в конце точку с запятой ;
}

fn change(g: &mut String) {
    g.push_str(", World")
}

// integer = 1, 5, 7, 200, 775

// float = 1.25, 7.25  и так далее

// i8, i16, i32, i128, isize

// u8, u16, u32, u128, usize не равно отрицательным числам

// mutable - даёт доступ к изменениям


