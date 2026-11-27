use std::io;

fn tak(cos: &str) -> f64 {
    println!("{cos}");

    let mut inp = String::new();

    io::stdin()
        .read_line(&mut inp)
        .expect("Blad");

    inp
        .trim()
        .parse::<f64>()
        .expect("Cannot convert to f64")
}

fn main() {
    println!("Witaj wybierz figure dla ktorej chcesz policzyc pole oraz obwod \n");

    loop {
        println!("\nKwadrat (1)");
        println!("Prostokat (2)");
        println!("Trojkat (3)");
        println!("Kolo (4)");
        println!("Trazpez (5)");
        println!();
        println!("Wybierz: ");

        let mut wybor = String::new();

        io::stdin()
            .read_line(&mut wybor)
            .expect("Nie mozna zczytac linii");

        let wybor: f64 = match wybor.trim().parse() {
            Ok(liczba) => liczba,
            Err(_) => {
                println!();
                print!("Musisz podac liczbe\n");
                continue;
            }
        };

        match wybor {
            1.0 => {
                let bok = tak("Podaj bok: ");

                if bok <= 0.0 {
                    println!("\nZaden z elementow figury nie moze byc ujemny");
                    continue;
                }

                let pole = bok.powf(2.0);
                let obwod = bok * 4.0;
                println!("Pole = {pole:.2}, obwod = {obwod:.2}");
                break;
            }

            2.0 => {
                let bok1 = tak("Podaj bok 1: ");
                let bok2 = tak("Podaj bok 2: ");

                if bok1 <= 0.0 || bok2 <= 0.0 {
                    println!("\nZaden z elementow figury nie moze byc ujemny");
                    continue;
                }

                let pole = bok1 * bok2;
                let obwod = 2.0 * (bok1 + bok2);
                println!("Pole = {pole:.2}, obwod = {obwod:.2}");
                break;
            }

            3.0 => {
                let podstawa = tak("Podaj podstawe: ");
                let bok1 = tak("Podaj bok 1: ");
                let bok2 = tak("Podaj bok 2: ");
                let wysokosc = tak("Podaj wysokosc: ");

                if bok1 <= 0.0 || bok2 <= 0.0 || podstawa <= 0.0 || wysokosc <= 0.0 {
                    println!("\nZaden z elementow figury nie moze byc ujemny");
                    continue;
                }

                let pole = (podstawa * wysokosc) / 2.0;
                let obwod = podstawa + bok1 + bok2;
                println!("Pole = {pole:.2}, obwod = {obwod:.2}");
                break;
            }

            4.0 => {
                let pi = 3.14;
                let promien = tak("Podaj promien (srednica / 2):");

                if promien <= 0.0 {
                    println!("\nZaden z elementow figury nie moze byc ujemny");
                    continue;
                }

                let pole = pi * (promien.powf(2.0));
                let obwod = 2.0 * pi * promien;
                println!("Pole = {pole:.2}, obwod = {obwod:.2}");
                break;
            }

            5.0 => {
                let podstawa_dolna = tak("Podaj podstawe dolna: ");
                let podstawa_gorna = tak("Podaj podstawe gorna: ");
                let bok1 = tak("Podaj bok 1: ");
                let bok2 = tak("Podaj bok 2: ");
                let wysokosc = tak("Podaj wysokosc: ");

                if bok1 <= 0.0 || bok2 <= 0.0 || podstawa_dolna <= 0.0 || podstawa_gorna <= 0.0 || wysokosc <= 0.0 {
                    println!("\nZaden z elementow figury nie moze byc ujemny");
                    continue;
                }

                let pole = ((podstawa_dolna + podstawa_gorna) * wysokosc) / 2.0;
                let obwod = podstawa_dolna + podstawa_gorna + bok1 + bok2;
                println!("Pole = {pole:.2}, obwod = {obwod:.2}");
                break;
            }

            _ => {
                println!("Podaj liczbe od 1 do 5");
                continue;
            }
        }
    }
}