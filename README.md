# randowiki

A simple cross-platform CLI app that displays a random Wikipedia article.

Example output:

```
$ randowiki

Bolachen
---
"Bolachen (the stress is on the second syllable; the "e" is also sounded) is a traditional card game for
3 players that is played in parts of southern Upper Bavaria, especially in the Rupertiwinkel area of
the Berchtesgaden Land, where there is a cultural influence from Salzburg, and the state of Salzburg itself.
It is a Bavarian variant of the more complex, old Austrian game of Préférence. Like its Bavarian cousin,
Wallachen, Bolachen is threatened by extinction." 

  -> see: https://en.wikipedia.org/wiki/Bolachen for more info

$
```

# Install

Prereqs: [Rust and cargo to compile](https://www.rust-lang.org/tools/install)

Install with the included Makefile:

```
$ make
```

Use `make install` to copy the binary to `/usr/local/bin` on Linux and Mac. For Windows copy the 
generated `randowiki.exe` to anywhere. 

Alternatively you can also just:

```
$ cargo build --release
```

# License

[![License](https://img.shields.io/badge/License-BSD%203--Clause-blue.svg)](https://opensource.org/licenses/BSD-3-Clause)