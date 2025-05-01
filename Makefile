ifeq ($(OS), Windows_NT)
	prog :=randowiki.exe
else
	prog :=randowiki
	install_tgt :=/usr/local/bin
endif

build:
	cargo build --release
install:
	cp target/release/$(prog) $(install_tgt)/$(prog)

all: build install
