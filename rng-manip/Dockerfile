FROM node:22-alpine
WORKDIR /tool
COPY package.json ./
COPY server ./server
COPY site ./site
ENV HOST=0.0.0.0 PORT=8000
EXPOSE 8000
USER node
CMD ["node", "server/main.js"]
