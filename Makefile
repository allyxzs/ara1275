.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1275 demo
serve: build
	./bin/ara1275 serve
grafico: build
	./bin/ara1275 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1275 grafico /tmp/ara1275-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1275-grafico-check.svg
	./bin/ara1275 demo > /dev/null
	./bin/ara1275 plan exemplo/treinamento.json > /dev/null
clean:
	cargo clean
