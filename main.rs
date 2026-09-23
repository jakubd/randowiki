use reqwest::blocking::get;
use reqwest::header::USER_AGENT;
use serde_json::Value;
use urlencoding::encode;
use std::io::{self, Write};

static UA: &str = "randomwiki page rust app";

fn get_random_page() -> Result<String, Box<dyn std::error::Error>> {
	// TODO set a user agent here
	let random_page_url = "https://en.wikipedia.org/w/api.php?action=query&list=random&rnlimit=1&rnnamespace=0&format=json";

	let client = reqwest::blocking::Client::new();
	let res = client.get(random_page_url)
		.header(USER_AGENT, UA)
		.send()?.text();

	return Ok(res?);
}

fn parse_random_title(given_body: &String) -> String {
	let v: Value = serde_json::from_str(&given_body).expect("failed to parse json");

	let title = match Some(v["query"]["random"][0]["title"].as_str()) {
		None => "",
		Some(g) => g.unwrap(),
	};
	return String::from(title);
}

fn parse_excerpt(given_body: &String) -> String {
	let v: Value = serde_json::from_str(&given_body).expect("failed to parse json");
    if let Some(pages) = v.get("query").and_then(|q| q.get("pages")) {
        for (_, page) in pages.as_object().unwrap() {
            if let Some(extract) = page.get("extract") {
                return String::from(extract.to_string());
            }
        }
    }
	return String::from("");
}

fn get_random_title() -> String {
	let body: String;
	body = get_random_page().expect("cant get random page");
	return parse_random_title(&body);
}

fn build_url_for_excerpt(given_title: &String) -> String {
	let fetch_url_stub: String = String::from("https://en.wikipedia.org/w/api.php?action=query&prop=extracts&exintro&explaintext&format=json&titles=");
	let title_encoded: String = String::from(encode(&given_title));
	return [fetch_url_stub, title_encoded].join("");
}

fn cleanup_excerpt(given_excerpt: &String) -> String {
	let mut cleaned_up: String = String::from(given_excerpt);
	//cleaned_up.remove(0);
	//cleaned_up.remove(cleaned_up.len() - 1);
	cleaned_up = cleaned_up.replace("\\n", "");
	cleaned_up = cleaned_up.replace("\\\"", "\"");
	return cleaned_up;
}

fn get_excerpt_for_title(given_title: &String) -> String {
	let url = build_url_for_excerpt(&given_title);
	let client = reqwest::blocking::Client::new();
	let client = reqwest::blocking::Client::new();
	let res = client.get(&url)
		.header(USER_AGENT, UA)
		.send();
	let body = res.expect("error parsing body").text().unwrap();
	let raw_excerpt = parse_excerpt(&body);
	return String::from(cleanup_excerpt(&raw_excerpt));
}

fn get_wiki_url_for_title(given_title: &String) -> String {
	let title_encoded: String = String::from(encode(&given_title));
	let wiki_stub = String::from("https://en.wikipedia.org/wiki/");
	return [wiki_stub, title_encoded].join("")
}

fn output_excerpt(given_ex: &String) {

	let mut length_exceed = false;
	let mut current_length = 0;
	let len_thresh = 80;

	for (_, word) in given_ex.split(" ").enumerate() {

		if !length_exceed {
			print!("{} ", word);
			io::stdout().flush().unwrap();
			current_length += word.len();
		} else {
			println!("{}", word);
			length_exceed = false;
			current_length = 0;
		}

		if current_length > len_thresh {
			length_exceed = true;
		}

	}
	println!("");
}

fn get_random_wiki() {
	let title = get_random_title();
	println!("{}", title);
	println!("---");
	println!("{}", &get_excerpt_for_title(&title));
	// output_excerpt(&cleanup_excerpt(&get_excerpt_for_title(&title)));
	// let wiki_url = get_wiki_url_for_title(&title);
	// println!("");
	// println!("  -> see: {} for more info", wiki_url);
	// println!();
}

fn main() { 
	get_random_wiki();
}