use std::io;
use std::cmp::Ordering;
use rand::RngExt;

fn main() {
    println!("Угадайте число");

    // uint
    let secret_number = rand::rng().random_range(..=10);

    let mut guess = String::new();
    io::stdin().read_line(&mut guess).expect("Не удалось прочитать строку");

    let guess: u32 = guess.trim().parse().expect("Введите число");

    println!("Секретное число: {secret_number}", secret_number = secret_number);
    println!("Вы загадали {guess}", guess = guess);

    match guess.cmp(&secret_number) {
        Ordering::Equal => {
            println!("Вы выйграли!");
        },
        Ordering::Less => println!("Число слишком малое"),
        Ordering::Greater => println!("Число слишком большое")
    }
}
