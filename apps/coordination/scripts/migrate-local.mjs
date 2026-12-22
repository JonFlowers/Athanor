import { readFileSync, mkdirSync, writeFileSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import path from 'node:path';
import { projectRoot } from './sites-env.mjs';

// Use the same local database ID and persistence directory as dev/build previews.
// An independent ignored config avoids resolving migrations against dist/server.
const buildPath=path.join(projectRoot,'dist/server/wrangler.json');
let built;
try { built=JSON.parse(readFileSync(buildPath,'utf8')); }
catch (error) { throw new Error('Build the site with npm run build before applying local migrations.',{cause:error}); }
const db=built.d1_databases?.find(entry=>entry.binding==='DB');
if(!db)throw new Error('The build has no DB binding. Check .openai/hosting.json and rebuild.');
const configPath=path.join(projectRoot,'.sites-runtime/local-d1.json');
mkdirSync(path.dirname(configPath),{recursive:true});
writeFileSync(configPath,JSON.stringify({name:'athanor-local-migrations',compatibility_date:built.compatibility_date,d1_databases:[{...db,migrations_dir:path.join(projectRoot,'drizzle')}]},null,2));
const result=spawnSync(process.execPath,[path.join(projectRoot,'node_modules/wrangler/bin/wrangler.js'),'d1','migrations','apply','DB','--local','--config',configPath,'--persist-to',path.join(projectRoot,'.wrangler/state')],{cwd:projectRoot,stdio:'inherit'});
if(result.error)throw result.error;
process.exit(result.status??1);
