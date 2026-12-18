.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara1871 demo

serve: build
	./bin/ara1871 serve

grafico: build
	./bin/ara1871 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test
	cargo build --release
	./bin/ara1871 grafico /tmp/ara1871-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1871-grafico-check.svg
	./bin/ara1871 demo > /dev/null
	./bin/ara1871 inspect exemplo/entrada.json > /dev/null

clean:
	cargo clean
