# 前端运行时镜像（静态文件已编译好，直接用 Nginx 托管）
FROM nginx:alpine

# 清除 Nginx 默认页面
RUN rm -rf /usr/share/nginx/html/*

# 复制已编译的前端静态文件（dist 相对于 web 构建上下文）
COPY dist /usr/share/nginx/html

# Nginx 配置：SPA 路由回退 + /api、/auth 反向代理到后端容器
RUN printf 'server {\n    listen 80;\n    server_name localhost;\n    root /usr/share/nginx/html;\n    index index.html;\n\n    location / {\n        try_files $uri $uri/ /index.html;\n    }\n\n    location /api {\n        proxy_pass http://rustxm-backend:8080;\n        proxy_set_header Host $host;\n        proxy_set_header X-Real-IP $remote_addr;\n        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;\n        proxy_set_header X-Forwarded-Proto $scheme;\n    }\n\n    location /auth {\n        proxy_pass http://rustxm-backend:8080;\n        proxy_set_header Host $host;\n        proxy_set_header X-Real-IP $remote_addr;\n        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;\n        proxy_set_header X-Forwarded-Proto $scheme;\n    }\n}\n' > /etc/nginx/conf.d/default.conf

EXPOSE 80

CMD ["nginx", "-g", "daemon off;"]
