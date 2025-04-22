# API Calls

random page
https://en.wikipedia.org/w/api.php?action=query&list=random&rnlimit=1&rnnamespace=0&format=json

Short Extract:
https://en.wikipedia.org/api/rest_v1/page/summary/{TITLE}
https://en.wikipedia.org/api/rest_v1/page/summary/Nyctimystes_hunti

Full Extract:
https://en.wikipedia.org/w/api.php?action=query&prop=extracts&exintro&explaintext&format=json&titles={TITLE}
example:
https://en.wikipedia.org/w/api.php?action=query&prop=extracts&exintro&explaintext&format=json&titles=Nyctimystes_hunti

to get the full article properly:
https://en.wikipedia.org/wiki/Nyctimystes_hunti