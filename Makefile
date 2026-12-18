.PHONY: build test demo grafico serve assets check clean

build:
	cargo build --release

test:
	cargo test

demo:
	./bin/ara1887 demo

grafico:
	./bin/ara1887 grafico > assets/grafico.svg

serve:
	./bin/ara1887 serve

assets:
	python3 tools/make_assets.py

check: test
	./bin/ara1887 grafico > /tmp/ara1887-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1887-grafico-check.svg
	./bin/ara1887 demo > /dev/null
	./bin/ara1887 deck exemplo/estudo.json > /dev/null

clean:
	rm -rf target node_modules dist __pycache__ tools/__pycache__ bin/.ara1887-bin
	find . -name __pycache__ -type d -prune -exec rm -rf {} + 2>/dev/null || true
