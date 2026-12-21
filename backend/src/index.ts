import { Hono } from "hono";
import { HTTPException } from "hono/http-exception";
import { apiRoutes } from "./api";
import { authRoutes } from "./auth";
import type { Bindings } from "./env";

const app = new Hono<{ Bindings: Bindings }>()
  .get("/health", (c) => c.json({ ok: true }))
  .route("/auth", authRoutes)
  .route("/api", apiRoutes);

app.notFound((c) => c.json({ error: "not found" }, 404));
app.onError((err, c) => {
  if (err instanceof HTTPException) return c.json({ error: err.message }, err.status);
  console.error(err);
  return c.json({ error: "internal error" }, 500);
});

export default app;
