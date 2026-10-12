import { invoke } from '@tauri-apps/api/core';
import { handleInvokeError } from '@/lib/utils';


export async function auth(): Promise<string> {
    try {
        return await invoke<string>('lb_auth');
    } catch (err) {
        const errorResponse = handleInvokeError(err);
        throw errorResponse;
    }
}