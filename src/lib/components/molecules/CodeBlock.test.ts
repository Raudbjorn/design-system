import { describe, expect, it, vi, beforeEach } from 'vitest';
import { render, screen } from '@testing-library/svelte';
import CodeBlock from './CodeBlock.svelte';

describe('CodeBlock', () => {
  beforeEach(() => {
    Object.assign(navigator, {
      clipboard: { writeText: vi.fn().mockResolvedValue(undefined) }
    });
  });

  it('renders plain code when no html provided', () => {
    render(CodeBlock, { code: 'const x = 1;' });
    expect(screen.getByText('const x = 1;')).toBeInTheDocument();
  });

  it('shows a filename header when given', () => {
    render(CodeBlock, { code: 'x', filename: 'app.ts' });
    expect(screen.getByText('app.ts')).toBeInTheDocument();
  });

  it('copies the code source on copy click', async () => {
    render(CodeBlock, { code: 'copy me' });
    screen.getByRole('button', { name: /copy/i }).click();
    expect(navigator.clipboard.writeText).toHaveBeenCalledWith('copy me');
  });

  it('renders tokenized html and still copies the code source, not the html', () => {
    const { container } = render(CodeBlock, {
      code: 'const x',
      html: '<span class="tok-keyword">const</span> x'
    });

    const token = container.querySelector('[data-sv="codeblock"] .tok-keyword');
    expect(token).not.toBeNull();
    expect(token).toHaveTextContent('const');

    screen.getByRole('button', { name: /copy/i }).click();
    expect(navigator.clipboard.writeText).toHaveBeenCalledWith('const x');
  });

  it('renders a numbered gutter when showLineNumbers is true', () => {
    const code = 'const a = 1;\nconst b = 2;\nconst c = 3;';
    const { container } = render(CodeBlock, { code, showLineNumbers: true });
    const items = container.querySelectorAll('ol.gutter li');
    expect(items).toHaveLength(3);
    expect(items[0]).toHaveTextContent('1');
    expect(items[2]).toHaveTextContent('3');
    expect(container.querySelector('ol.gutter')!.getAttribute('aria-hidden')).toBe('true');
  });

  it('renders no gutter when showLineNumbers is false or omitted', () => {
    const { container } = render(CodeBlock, { code: 'a\nb' });
    expect(container.querySelector('ol.gutter')).toBeNull();
  });

  it('gutter line count matches the code, not the html', () => {
    // Consumer passes mismatched html; gutter must track the canonical `code`.
    const code = 'one\ntwo\nthree\nfour';
    const html = '<span>one</span>'; // 1 line of HTML, 4 lines of source
    const { container } = render(CodeBlock, { code, html, showLineNumbers: true });
    expect(container.querySelectorAll('ol.gutter li')).toHaveLength(4);
  });
});
