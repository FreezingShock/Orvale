#!/bin/sh
# Renders splash.html to splash.png (640 by 400), the picture Windows shows while Orvale installs. Needs Playwright.
cd "$(dirname "$0")" && node -e "
const {chromium}=require('playwright');(async()=>{const b=await chromium.launch(),p=await b.newPage({viewport:{width:640,height:400}});
await p.goto('file://'+process.cwd()+'/splash.html');await p.waitForTimeout(400);await p.screenshot({path:'splash.png'});await b.close()})()"
