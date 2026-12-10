import { browser, expect } from '@wdio/globals';

// T02-AC5
describe('desktop app', () => {
  it('t02_ac5 launches and shows the window title', async () => {
    await browser.waitUntil(async () => (await browser.getTitle()) !== '');
    await expect(browser).toHaveTitle('iSupply Mail');
  });
});
