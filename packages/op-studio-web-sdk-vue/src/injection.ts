import type { InjectionKey, ShallowRef } from 'vue';
import type { OpViewer } from '@zseven-w/op-studio-web-sdk';
export const viewerKey: InjectionKey<ShallowRef<OpViewer | null>> = Symbol('op-studio-web-sdk-viewer');
