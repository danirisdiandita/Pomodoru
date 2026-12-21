import { z } from "zod";

export type Bindings = {
  DB: D1Database;
  AUTH_MODE?: string;
  ACCESS_TEAM_DOMAIN?: string;
  ACCESS_AUD?: string;
  DEV_JWT_SECRET?: string;
};

export const AuthConfig = z.discriminatedUnion("AUTH_MODE", [
  z.object({ AUTH_MODE: z.literal("dev"), DEV_JWT_SECRET: z.string().min(1) }),
  z.object({
    AUTH_MODE: z.literal("access"),
    ACCESS_TEAM_DOMAIN: z.string().min(1),
    ACCESS_AUD: z.string().min(1),
  }),
]);
export type AuthConfig = z.infer<typeof AuthConfig>;
