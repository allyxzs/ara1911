.PHONY: build test demo grafico serve assets check clean
build:
	cargo build --release
test:
	cargo test
demo:
	./bin/ara1911 demo
grafico:
	./bin/ara1911 grafico assets/grafico.svg
serve:
	./bin/ara1911 serve
assets:
	python3 tools/make_assets.py
check: test
	./bin/ara1911 grafico /tmp/ara1911-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1911-grafico-check.svg
	./bin/ara1911 demo > /dev/null
	./bin/ara1911 rice exemplo/rice.json > /dev/null
clean:
	cargo clean
