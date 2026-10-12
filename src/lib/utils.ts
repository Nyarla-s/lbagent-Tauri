// src/lib/utils.ts
import { type ClassValue, clsx } from "clsx"
import { twMerge } from "tailwind-merge"
import type { ErrorResponse } from "@/types/chat"

export function cn(...inputs: ClassValue[]) {
    return twMerge(clsx(inputs))
}

/**
 * 解析 Tauri invoke 抛出的错误，提取 ErrorResponse 信息
 * 并在控制台打印由 code 和 message 拼接成的字符串
 */
export function handleInvokeError(err: unknown): ErrorResponse {
    let errorResponse: ErrorResponse = {
        code: -1,
        message: '未知错误'
    };

    // Tauri invoke 错误通常以字符串形式抛出，内容是 JSON 序列化的 ErrorResponse
    if (typeof err === 'string') {
        try {
            const parsed = JSON.parse(err);
            if (parsed.code !== undefined && parsed.message !== undefined) {
                errorResponse = {
                    code: parsed.code,
                    message: parsed.message,
                    trace_id: parsed.trace_id
                };
            }
        } catch {
            // 如果不是 JSON，直接使用字符串作为 message
            errorResponse.message = err;
        }
    } else if (err instanceof Error) {
        // Error 对象，尝试解析 message
        try {
            const parsed = JSON.parse(err.message);
            if (parsed.code !== undefined && parsed.message !== undefined) {
                errorResponse = {
                    code: parsed.code,
                    message: parsed.message,
                    trace_id: parsed.trace_id
                };
            } else {
                errorResponse.message = err.message;
            }
        } catch {
            errorResponse.message = err.message;
        }
    } else if (err && typeof err === 'object') {
        // 直接是 ErrorResponse 对象
        const obj = err as Record<string, unknown>;
        if (typeof obj.code === 'number' && typeof obj.message === 'string') {
            errorResponse = {
                code: obj.code,
                message: obj.message,
                trace_id: obj.trace_id as string | undefined
            };
        }
    }

    // 在控制台打印由 code 和 message 拼接成的字符串
    console.error(`[Error ${errorResponse.code}]: ${errorResponse.message}`);

    return errorResponse;
}
