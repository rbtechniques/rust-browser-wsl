const fs = require('fs');
const path = 'C:\\Users\\Babal\\.local\\share\\opencode\\worktree\\bc98fe\\mighty-cactus\\src\\main.rs';
const newHtmlPath = 'C:\\Users\\Babal\\.local\\share\\opencode\\worktree\\bc98fe\\mighty-cactus\\src\\home_html_new.rs';
let content = fs.readFileSync(path, 'utf8');
const newHomeHtml = fs.readFileSync(newHtmlPath, 'utf8');
const startIdx = content.indexOf('const HOME_HTML');
const endIdx = content.indexOf('const SETTINGS_HTML');
if (startIdx !== -1 && endIdx !== -1) {
    const updatedContent = content.substring(0, startIdx) + newHomeHtml + '\n\n' + content.substring(endIdx);
    fs.writeFileSync(path, updatedContent, 'utf8');
    console.log('SUCCESS');
} else {
    console.log('FAILED');
}
