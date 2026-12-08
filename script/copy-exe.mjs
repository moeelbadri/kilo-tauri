// Copy the Tauri executable to the project root after build
import { cp, mkdir } from 'fs/promises';
import { fileURLToPath } from 'url';
import { dirname, join } from 'path';

const __filename = fileURLToPath(import.meta.url);
const __dirname = dirname(__filename);
const projectRoot = join(__dirname, '..');
const targetDir = join(projectRoot, 'src-tauri', 'target', 'x86_64-pc-windows-msvc', 'release');

// Source exe path
const sourceExe = join(targetDir, 'kilo-tauri.exe');

// Target paths
const targetExeRoot = join(projectRoot, 'kilo-tauri.exe');
const targetExeBin = join(projectRoot, 'bin', 'kilo-tauri.exe');

async function main() {
  console.log('Copying Tauri executable to project root...');

  // Create bin directory if it doesn't exist
  await mkdir(join(projectRoot, 'bin'), { recursive: true });

  try {
    // Copy to project root
    await cp(sourceExe, targetExeRoot);
    console.log(`Copied to: ${targetExeRoot}`);

    // Copy to bin directory
    await cp(sourceExe, targetExeBin);
    console.log(`Copied to: ${targetExeBin}`);
  } catch (err) {
    console.error(`Error copying executable: ${err.message}`);
    console.error('Source:', sourceExe);
    process.exit(1);
  }
}

main();
