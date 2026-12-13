FROM golang:1.27-alpine3.24 AS builder
WORKDIR /github.com/tjhorner/schema.tl
RUN apk --no-cache --no-progress add --virtual \
  build-deps \
  build-base
COPY . .
RUN make build

FROM alpine:3.24
ENV TZ=Asia/Shanghai
WORKDIR /app
COPY --from=builder /github.com/tjhorner/schema.tl/tl-explorer .
EXPOSE 8080
ENTRYPOINT ["/app/tl-explorer"]
