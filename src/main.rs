use std::io; 
use serde::{Deserialize}; 
use colored::*;


// Struct to deserialize the JSON data respond from the openWeatherMap API 
#[derive(Deserialize, Debug)]
struct WeatherResponse {
    weather: Vec<Weather>, 
    main: Main, 
    winf: Wind, 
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