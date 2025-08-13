use std::{io, string}; 
use reqwest::Response;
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


