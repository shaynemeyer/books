import asyncio
from playwright.async_api import async_playwright
async def main():
    async with async_playwright() as p:
        b=await p.chromium.launch(executable_path="/usr/bin/google-chrome",args=["--no-sandbox","--allow-file-access-from-files"])
        pg=await b.new_page(viewport={"width":1280,"height":900})
        await pg.goto("file:///tmp/buildrepo/how-pdf-works/index.html"); await pg.wait_for_timeout(800)
        for i,id in enumerate(["123-the-page-tree","152-what-an-element-points-to"]):
            await pg.evaluate(f"document.getElementById('{id}').scrollIntoView()"); await pg.wait_for_timeout(400)
            await pg.screenshot(path=f"/tmp/p5_{i}.png")
        print("broken", await pg.evaluate("[...document.querySelectorAll('img')].filter(i=>!i.complete||i.naturalWidth==0).map(i=>i.src)"))
        await b.close()
asyncio.run(main())
