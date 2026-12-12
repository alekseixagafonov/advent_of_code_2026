fn main() {
    let seed: Vec<char> = "rdjqmwtp".chars().collect();
    let seed_len = seed.len() as u128;
    let start = 100_000_000_000_000_u128 + 1672;
    let password_len = 16_u128;
    let mut password = String::new();

    // 1. Разбираем каждую из 16 позиций пароля отдельно.
    for offset in 0..password_len {
        let mut position = start + offset;

        while position > seed_len {
            // 2. Ищем первый шаг, после которого эта позиция уже есть.
            let mut low = 1;
            let mut high = position;

            while low < high {
                let mid = low + (high - low) / 2;
                let length = seed_len + mid * (mid + 1) / 2;

                if length >= position {
                    high = mid; // Этот шаг подходит. Ищем раньше.
                } else {
                    low = mid + 1; // Строка ещё короткая. Ищем позже.
                }
            }

            // 3. Переходим на позицию, откуда скопировали букву.
            let step = low;
            let length = seed_len + step * (step + 1) / 2;
            position = step + (length - position);
        }

        // 4. Мы дошли до seed. В Rust индексы начинаются с нуля.
        password.push(seed[(position - 1) as usize]);
    }

    println!("{password}");
}
