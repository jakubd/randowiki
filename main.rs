use reqwest::blocking::get;
use serde_json::Value;
use urlencoding::encode;

fn get_random_page() -> Result<String, Box<dyn std::error::Error>> {
	let random_page_url = "https://en.wikipedia.org/w/api.php?action=query&list=random&rnlimit=1&rnnamespace=0&format=json";
	return Ok(get(random_page_url)?.text()?);
}

fn get_random_title() -> String {
	let body: String;
	body = get_random_page().expect("cant get random page");

	let v: Value = serde_json::from_str(&body).expect("failed to parse json");

	let title = match Some(v["query"]["random"][0]["title"].as_str()) {
		None => "",
		Some(g) => g.unwrap(),
	};
	return String::from(title);
}

fn get_random_fetch_url() -> String {
	let title = get_random_title();
	let fetch_url_stub: String = String::from("https://en.wikipedia.org/w/api.php?action=query&prop=extracts&exintro&explaintext&format=json&titles=");
	let title_encoded: String = String::from(encode(&title));
	return [fetch_url_stub, title_encoded].join("");
}

fn main() {
	println!("{}", get_random_fetch_url());
}