import type { Face, FaceThemes, Theme } from '../types';

export const CLASSIC_THEMES: FaceThemes = {
  idle: 'classic',
  thinking: 'classic',
  happy: 'classic',
  surprised: 'classic',
  error: 'classic',
  sleeping: 'classic',
};

export const THEMES: { key: Theme; label: string }[] = [
  { key: 'classic', label: 'Clássico' },
  { key: 'xmas', label: 'Natal' },
  { key: 'pixel', label: 'Pixel retrô' },
  { key: 'cat', label: 'Gatinho' },
];

export const FACES: { key: Face; label: string }[] = [
  { key: 'idle', label: 'Ocioso' },
  { key: 'thinking', label: 'Pensando' },
  { key: 'happy', label: 'Pronto' },
  { key: 'surprised', label: 'Precisa de você' },
  { key: 'error', label: 'Erro' },
  { key: 'sleeping', label: 'Dormindo' },
];
