# 后端运行时镜像
FROM alpine:latest

# 安装运行时依赖（CA 证书 + 时区数据 + libgcc/libstdc++ 运行库）
RUN apk add --no-cache ca-certificates tzdata libgcc libstdc++ \
    && ln -fs /usr/share/zoneinfo/Asia/Shanghai /etc/localtime \
    && echo "Asia/Shanghai" > /etc/timezone

WORKDIR /app

# 可执行文件与配置文件放在同一目录 /app 下
COPY target/release/rustxm ./rustxm
COPY config.yml ./config.yml

# 容器内监听 0.0.0.0，允许其他容器通过容器名访问（覆盖 config.yml 的 127.0.0.1）
ENV APP__SERVER__HOST=0.0.0.0

# 赋予可执行权限
RUN chmod +x ./rustxm

# 后端端口
EXPOSE 8080

# 启动后端
ENTRYPOINT ["./rustxm"]
