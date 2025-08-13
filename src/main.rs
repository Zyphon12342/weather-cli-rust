use std::{io, string}; 
use reqwest::Response;
use dotenvy::dotenv;
use std::env;
use serde::{Deserialize}; 
use colored::*;


// Struct to deserialize the JSON data respond from the openWeatherMap API 
#[derive(Deserialize, Debug)]
struct WeatherResponse {
    weather: Vec<Weather>, 
    main: Main, 
    wind: Wind, 
    name: String, 
}

// Struct to represent weather description 
#[derive(Deserialize, Debug)]
struct Weather {
    description: String, 
}

// Struct to represent the main weather parameters 
#[derive(Deserialize, Debug)]
struct Main {
    temp: f64, 
    humidity: f64, 
    pressure: f64, 
}

// Struct to represent wind information 
#[derive(Deserialize, Debug)]
struct Wind {
    speed: f64, 
}

// Function to get the weather information from OpenWeatherMap API 
fn get_weather_info(city: &str, country_code: &str, api_key: &str) ->
Result<WeatherResponse, reqwest::Error> {
    let url: String = format!("https://api.openweathermap.org/data/2.5/weather?q={},{}&units=metric&appid={}"
    , city, country_code, api_key); 
    
    let response = reqwest::blocking::get(&url)?; 
    let response_json: WeatherResponse = response.json::<WeatherResponse>()?; 
    Ok(response_json)
}


// Function to display weather information 
fn display_weather_info(response: &WeatherResponse) {
    // Extract the json coded information
    let description: &String = &response.weather[0].description; 
    let temperature: f64 = response.main.temp;
    let humidity: f64 = response.main.humidity;
    let pressure: f64 = response.main.pressure;
    let wind_speed: f64 = response.wind.speed;
    let weather_text = format!(
        "Weather in {}: {} 
        Temperature: {:.1}°C 
        Humidity: {:.1}% 
        Pressure: {:.1} hPa 
        Wind Speed: {:.1} m/s",
        response.name, description, (temperature), humidity, pressure, wind_speed,
    ); 
    
    // Coloring the weather text based on weather conditions
    let weather_text_colored: ColoredString = match description.as_str() {
        "clear sky" => weather_text.bright_yellow(),
        "few clouds" | "scattered clouds" | "broken clouds" =>
            weather_text.bright_blue(),
        "overcast clouds" | "mist" | "haze" | "smoke" | "sand" |
        "dust" | "fog" | "squalls" => weather_text.dimmed(),
        "shower rain" | "rain" | "thunderstorm" | "snow" =>
            weather_text.bright_cyan(),
        _ => weather_text.normal(),
    };
    println!("{}", weather_text_colored);
    // Function to get emoji based on temperature
    fn get_temp_emoji(temperature: f64) -> &'static str {
        if temperature < 0.0 {
            "❄️"
        } else if temperature >= 0.0 && temperature < 10.0 {
            "☁️"
        } else if temperature >= 10.0 && temperature < 20.0 {
            "🌤️"
        } else if temperature >= 20.0 && temperature < 30.0 {
            "⛅"
        } else {
            "🔥"
        }
    }

}

fn main () {
    // load api key 
    dotenv().ok();
    let api_key = match env::var("API_KEY") {
        Ok(key) => key,
        Err(_) => {
            eprintln!("Error: API_KEY is not set in environment variables.");
            std::process::exit(1);
        }
    };
    println!("{}", api_key); 
    println!("{}", "Welcome to Weather Station!".bright_yellow());
    loop {
        // Reading City
        println!("{}", "Please enter the name of the city:".bright_green());
        let mut city = String::new();
        io::stdin().read_line(&mut city).expect("Failed to read input!");
        let city: &str = city.trim();

        println!("{}", "Please enter the country code (e.g., US for United States):".bright_green());
        let mut country_code = String::new();
        io::stdin().read_line(&mut country_code).expect("Failed to read input");
        let country_code = country_code.trim();

        //calling the function to get weather information
        match get_weather_info(city, country_code, &api_key) {
            Ok(response) => {
                display_weather_info(&response);
            }
            Err(err) => {
                eprintln!("Error {}", err);
            }
        }; 

        println!("{}", "Do you want to check another city? (yes/no)".bright_green());
        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("Failed to read input");
        let input:String = input.trim().to_lowercase();

        if input != "yes" {
            println!("{}", "Thank you for using Weather Station!".bright_yellow());
            break;
        }
    }


}