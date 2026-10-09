import { invoke } from '@tauri-apps/api/core';


export async function auth(): Promise<string> {
    return invoke<string>('lb_auth');
}