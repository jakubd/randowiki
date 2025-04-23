use reqwest::blocking::get;

fn get_random_page() -> Result<String, Box<dyn std::error::Error>> {
	let random_page_url = "https://en.wikipedia.org/w/api.php?action=query&list=random&rnlimit=1&rnnamespace=0&format=json";
	let body = get(random_page_url)?.text()?;
	return Ok(body);
}

fn main() {

	let body: String;

	match get_random_page() {
		Ok(value) => body = value,
		Err(error) => panic!("can't get random page: {}", error),
	}

	println!("{}",body);
}

