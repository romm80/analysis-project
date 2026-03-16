// Пусть есть логи:
// System(requestid):
// - trace
// - error
// App(requestid):
// - trace
// - error
// - journal (человекочитаемая сводка)

// Есть прототип штуки, которая умеет:
// - парсить логи
// - фильтровать
//  -- по requestid
//  -- по ошибкам
//  -- по изменению счёта (купить/продать)

use analysis::parse;
use std::fs::File;

// Модель данных:
// - Пользователь (userid, имя)
// - Вещи
//  -- Предмет (assetid, название)
//  -- Набор (assetid, количество)
//      comment{-- Собственность (assetid, userid владельца, количество)}
//  -- Таблица предложения (assetid на assetid, userid продавца)
//  -- Таблица спроса (assetid на assetid, userid покупателя)
// - Операция App
//  -- Journal
//   --- Создать пользователя userid с уставным капиталом от 10usd и выше
//   --- Удалить пользователя
//   --- Зарегистрировать assetid с ликвидностью от 50usd
//   --- Удалить assetid (весь asset должен принадлежать пользователю)
//   --- Внести usd для userid (usd (aka доллар сша) - это тип asset)
//   --- Вывести usd для userid
//   --- Купить asset
//   --- Продать asset
//  -- Trace
//   --- Соединить с биржей
//   --- Получить данные с биржи
//   --- Локальная проверка корректности (упреждение ошибок в ответе)
//   --- Отправить запрос в биржу
//   --- Получить ответ от биржи
//  -- Error
//   --- нет asset
//   --- системная ошибка
// - Операция System
//  -- Trace
//   --- Отправить запрос
//   --- Получить ответ
//  -- Error
//   --- нет сети
//   --- отказано в доступе
fn main() {
    println!("Placeholder для экспериментов с cli");

    if let Err(e) = parse_demo() {
        eprintln!("parse demo error: {}", e);
    }

    let args = std::env::args().collect::<Vec<_>>();
    match args.get(1) {
        Some(filename) => match open_file(filename) {
            Ok(f) => {
                parse_file(f);
            }
            Err(e) => {
                eprintln!("open file error: {}", e);
            }
        },
        None => {
            eprintln!("usage: {} <file>", args[0]);
        }
    }
}

fn parse_demo() -> anyhow::Result<()> {
    let parsing_demo =
        r#"[UserBackets{"user_id":"Bob","backets":[Backet{"asset_id":"milk","count":3,},],},]"#;
    let announcements: (_, parse::Announcements) = parse::just_parse(parsing_demo)?;
    println!("demo-parsed: {:?}", announcements);
    Ok(())
}

fn open_file(filename: &str) -> anyhow::Result<File> {
    println!(
        "Trying opening file '{}' from directory '{}'",
        filename,
        std::env::current_dir()?.to_string_lossy()
    );
    Ok(File::open(filename)?)
}

fn parse_file(file: File) {
    let logs = analysis::read_log(file, analysis::LogLevel::ReadModeAll, vec![]);
    println!("got logs:");
    logs.iter().for_each(|parsed| println!("  {:?}", parsed));
}
