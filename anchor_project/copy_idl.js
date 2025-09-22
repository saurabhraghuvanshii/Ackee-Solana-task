const fs = require('fs');
const path = require('path');

// Copy IDL from target to frontend
const sourcePath = path.join(__dirname, 'target/idl/blog_sol.json');
const destPath = path.join(__dirname, '../frontend/app/src/idl.json');

try {
    if (fs.existsSync(sourcePath)) {
        fs.copyFileSync(sourcePath, destPath);
        console.log('✅ IDL copied successfully to frontend');
    } else {
        console.log('⚠️  IDL file not found at:', sourcePath);
        console.log('   Make sure to run "anchor build" first');
    }
} catch (error) {
    console.error('❌ Error copying IDL:', error.message);
}
