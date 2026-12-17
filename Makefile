.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1115 demo
serve: build
	./bin/ara1115 serve
grafico: build
	./bin/ara1115 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1115 grafico /tmp/ara1115-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1115-grafico-check.svg
	./bin/ara1115 demo > /dev/null
	./bin/ara1115 companion exemplo/checkins.json > /dev/null
clean:
	cargo clean
