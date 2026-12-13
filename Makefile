.PHONY: run
run:
	go run .

.PHONY: dev
dev:
	go tool mygo dev

.PHONY: build
build:
	go tool mygo build

.PHONY: test
test:
	go test ./...

.PHONY: vet
vet:
	go vet ./...
	go tool mygo vet .

.PHONY: fmt
fmt:
	gofmt -s -w main.go internal

.PHONY: check
check: fmt vet test

.PHONY: clean
clean:
	rm -rf build
