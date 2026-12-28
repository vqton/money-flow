import { describe, expect, it } from 'vitest';
import { amountInWordsVi } from './amountInWords';

describe('amountInWordsVi', () => {
  it('converts integer and decimal VND strings via BigInt', () => {
    expect(amountInWordsVi('0')).toBe('Không đồng chẵn');
    expect(amountInWordsVi('1500000.0000')).toBe('Một triệu năm trăm nghìn đồng chẵn');
    expect(amountInWordsVi('21000050')).toBe('Hai mươi mốt triệu không trăm năm mươi đồng chẵn');
    expect(amountInWordsVi('105000')).toBe('Một trăm lẻ năm nghìn đồng chẵn');
  });
});
