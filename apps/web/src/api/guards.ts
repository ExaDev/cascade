// Runtime type guards for the hand-written routes' responses.
// Each guard checks the minimal set of key fields needed to distinguish the
// response shape. This is not exhaustive schema validation: it provides basic
// runtime safety at the JSON boundary while satisfying the strict type-narrowing
// requirements of the ESLint `consistent-type-assertions: never` rule.
// Capability outputs are not checked here: the daemon validates each against its contract before answering.

import type { CapabilityToken, HealthResponse } from './types';

export function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function isStringField(value: Record<string, unknown>, key: string): boolean {
  return key in value && typeof value[key] === 'string';
}

export function isCapabilityToken(value: unknown): value is CapabilityToken {
  if (!isRecord(value)) return false;
  return isStringField(value, 'token_id')
    && isStringField(value, 'issuer')
    && isStringField(value, 'bearer')
    && isStringField(value, 'capability')
    && isStringField(value, 'expires')
    && isStringField(value, 'issued_at')
    && 'scope' in value;
}

export function isHealthResponse(value: unknown): value is HealthResponse {
  if (!isRecord(value)) return false;
  return value.status === 'ok';
}

export function isDeviceCodeResponse(value: unknown): value is { code: string; poll_secret: string; expires_in: number } {
  if (!isRecord(value)) return false;
  return isStringField(value, 'code') && isStringField(value, 'poll_secret') && typeof value.expires_in === 'number';
}

export function isDevicePollResponse(value: unknown): value is { status: string; token?: CapabilityToken } {
  if (!isRecord(value)) return false;
  return isStringField(value, 'status');
}
