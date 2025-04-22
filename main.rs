fn main() -> Result<(), Box<dyn std::error::Error>>{
	
	let random_page_url = "https://en.wikipedia.org/w/api.php?action=query&list=random&rnlimit=1&rnnamespace=0&format=json";
	let summary_url_stub = "https://en.wikipedia.org/api/rest_v1/page/summary/";
	let extract_url_stub = "https://en.wikipedia.org/w/api.php?action=query&prop=extracts&exintro&explaintext&format=json&titles=";

	let body = reqwest::blocking::get(random_page_url)?.text()?;
	println!("body = {body:?}");
	Ok(())
}