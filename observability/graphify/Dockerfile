FROM python:3.12-slim
WORKDIR /app
# Instala graphifyy[mcp] en build (requiere red en build; fijar versión en despliegue real).
ARG GRAPHIFYY_VERSION=
RUN pip install --no-cache-dir "graphifyy[mcp]${GRAPHIFYY_VERSION}"
EXPOSE 8765
ENTRYPOINT ["graphify-mcp"]
