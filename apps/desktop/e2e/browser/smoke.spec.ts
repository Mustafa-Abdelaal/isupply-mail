import { expect, test } from '@playwright/test';

// T02-AC4
test('t02_ac4 the UI runs in a browser against the mocked bridge', async ({ page }) => {
  const errors: string[] = [];
  page.on('pageerror', (error) => errors.push(error.message));
  await page.goto('/');
  await expect(page.getByRole('heading', { name: /iSupply Mail|\p{Script=Arabic}/u })).toBeVisible();
  expect(await page.evaluate(() => '__TAURI_INTERNALS__' in window)).toBe(true);
  expect(errors).toEqual([]);
});
