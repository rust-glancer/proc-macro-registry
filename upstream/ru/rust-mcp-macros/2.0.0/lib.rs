#![allow(dead_code)]

use rust_mcp_sdk::macros::{
    JsonSchema, mcp_elicit, mcp_prompt, mcp_resource, mcp_resource_template, mcp_tool,
};
use rust_mcp_sdk::schema::{
    ElicitRequestParams, GetPromptRequestParams, Resource, ResourceTemplate, Tool,
};

#[mcp_tool(name = "weather", description = "Get the current weather for a city")]
#[derive(JsonSchema)]
struct Weather {
    city: String,
}

#[mcp_prompt(name = "greeting", title = "Greet a visitor")]
struct Greeting {
    name: String,
}

#[mcp_elicit(message = "Choose a city")]
#[derive(JsonSchema)]
struct Choose {
    city: String,
}

#[mcp_resource(name = "cities", uri = "file:///cities.json")]
struct Cities;

#[mcp_resource_template(name = "city", uri_template = "file:///{city}.json")]
struct City;

fn check() {
    let _: Tool = Weather::tool();
    let _: serde_json::Map<String, serde_json::Value> = Weather::json_schema();
    let _: GetPromptRequestParams = Greeting::request_params();
    let _: ElicitRequestParams = Choose::elicit_request_params();
    let _: Resource = Cities::resource();
    let _: ResourceTemplate = City::resource_template();
}
