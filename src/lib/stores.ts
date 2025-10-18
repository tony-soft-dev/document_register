import { writable } from 'svelte/store';
import type { Case } from './types';

export const cases = writable<Case[]>([]);
export const currentCaseIndex = writable<number>(0);
export const selectedFileIndex = writable<number>(-1);
export const employeeFolderPath = writable<string>("");
export const isScanning = writable<boolean>(false);
export const errors = writable<string[]>([]);
