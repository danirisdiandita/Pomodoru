import type { ValidationTargets } from "hono";
import { validator } from "hono/validator";
import { z } from "zod";

/** Parses one request part with a shared zod schema, answering 400 `{ error }` on failure. */
export const parse = <Target extends keyof ValidationTargets, Schema extends z.ZodType>(
  target: Target,
  schema: Schema,
) =>
  validator(target, (value, c) => {
    const result = schema.safeParse(value);
    if (!result.success) return c.json({ error: z.prettifyError(result.error) }, 400);
    return result.data as z.output<Schema>;
  });
