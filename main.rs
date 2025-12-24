use std::io;  // Для ввода вывода

fn main() {
    println!("=== Простой калькулятор на Rust ===");
    
    loop {
        println!("\nВыберите операцию:");
        println!("1. Сложение");
        println!("2. Вычитание");
        println!("3. Умножение");
        println!("4. Деление");
        println!("5. Выход");
        
        let mut choice = String::new();
        
        io::stdin()
            .read_line(&mut choice)
            .expect("Не удалось прочитать строку");
            
        let choice: u32 = match choice.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Пожалуйста, введите число!");
                continue;
            }
        };
        
        if choice == 5 {
            println!("Выход из программы.");
            break;
        }
        
        if choice < 1 || choice > 4 {
            println!("Неверный выбор. Попробуйте снова.");
            continue;
        }
        
        // Ввод двух чисел
        let (num1, num2) = get_numbers();
        
        // Выполнение операции с помощью match
        match choice {
            1 => println!("Результат: {} + {} = {}", num1, num2, num1 + num2),
            2 => println!("Результат: {} - {} = {}", num1, num2, num1 - num2),
            3 => println!("Результат: {} × {} = {}", num1, num2, num1 * num2),
            4 => {
                if num2 == 0.0 {
                    println!("Ошибка: деление на ноль!");
                } else {
                    println!("Результат: {} ÷ {} = {}", num1, num2, num1 / num2);
                }
            },
            _ => println!("Неожиданная ошибка"),
        }
    }
}

// Функция, возвращающая кортеж из двух чисел
fn get_numbers() -> (f64, f64) {
    println!("Введите первое число:");
    let num1 = read_number();
    
    println!("Введите второе число:");
    let num2 = read_number();
    
    (num1, num2)
}

// Вспомогательная функция для чтения числа
fn read_number() -> f64 {
    loop {
        let mut input = String::new();
        
        io::stdin()
            .read_line(&mut input)
            .expect("Не удалось прочитать строку");
            
        match input.trim().parse() {
            Ok(num) => return num,
            Err(_) => println!("Пожалуйста, введите корректное число!"),
        }
    }
}