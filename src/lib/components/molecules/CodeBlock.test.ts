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

  it('does not render line numbers by default', () => {
    const { container } = render(CodeBlock, { code: 'first\nsecond' });
    expect(container.querySelector('[data-sv="codeblock"] .gutter')).toBeNull();
  });

  it('renders a line-number gutter when showLineNumbers is true', () => {
    const { container } = render(CodeBlock, {
      code: 'first\nsecond\nthird\n',
      showLineNumbers: true
    });

    const block = container.querySelector('[data-sv="codeblock"]');
    const gutter = container.querySelector('[data-sv="codeblock"] .gutter');
    const lines = gutter?.querySelectorAll('li') ?? [];

    expect(block).toHaveAttribute('data-numbered', 'true');
    expect(gutter).not.toBeNull();
    expect(lines).toHaveLength(3);
    expect(gutter).toHaveTextContent('1');
    expect(gutter).toHaveTextContent('3');
  });

  it('derives line-number count from rendered html when html is provided', () => {
    const { container } = render(CodeBlock, {
      code: 'first\nsecond',
      html: '<span class="tok-var">first</span>\n<span class="tok-var">second</span>\n<span class="tok-var">third</span>',
      showLineNumbers: true
    });

    const lines = container.querySelectorAll('[data-sv="codeblock"] .gutter li');
    expect(lines).toHaveLength(3);
    expect(lines.item(2)).toHaveTextContent('3');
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
});
