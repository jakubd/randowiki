use reqwest::blocking::get;

fn get_random_page() -> Result<String, Box<dyn std::error::Error>> {
	let random_page_url = "https://en.wikipedia.org/w/api.php?action=query&list=random&rnlimit=1&rnnamespace=0&format=json";
	return Ok(get(random_page_url)?.text()?);
}

fn main() {

	let body: String;
	body = get_random_page().expect("cant get random page");
	
	println!("{}",body);
}