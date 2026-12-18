use std::io;

fn main() {
    loop {
        println!("Converting Temperature between Fahrenheit to celsius");
        println!("Enter Temperature in Fahrenheit or press q to exit:  ");
        let mut fah = String::new();
        io::stdin()
            .read_line(&mut fah)
            .expect("Failed to read line");
        let fah = fah.trim();
        if fah.eq_ignore_ascii_case("q"){
            break;
        }
        let fah: f32 = match fah.parse(){
            Ok(num) => num,
            Err(_) => continue,
        };
        println!("Your entered temperature is {fah}");
        let cel: f32 = (fah - 32.0) * (5.0/9.0);
        println!("Temperature in celsius is : {:.2}", cel);
    }
}
