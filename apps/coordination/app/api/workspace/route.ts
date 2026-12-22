import { env } from 'cloudflare:workers';
export const dynamic='force-dynamic';
export async function GET(req:Request){
 const owner=req.headers.get('oai-authenticated-user-id');
 if(!owner)return Response.json({error:'Sign in to access your workspace.'},{status:401});
 if(!env.DB)return Response.json({error:'Storage unavailable'},{status:503});
 const row=await env.DB.prepare('SELECT payload,revision FROM workspaces WHERE owner=?').bind(owner).first<{payload:string,revision:number}>();
 return Response.json(row?{data:JSON.parse(row.payload),revision:row.revision}:{data:null,revision:0},{headers:{'Cache-Control':'no-store'}});
}
export async function PUT(req:Request){
 const owner=req.headers.get('oai-authenticated-user-id');
 if(!owner)return Response.json({error:'Sign in to save your workspace.'},{status:401});
 if(req.headers.get('origin') && req.headers.get('origin')!==new URL(req.url).origin)return Response.json({error:'Invalid origin'},{status:403});
 if(!env.DB)return Response.json({error:'Storage unavailable'},{status:503});
 const raw=await req.text();if(raw.length>1800000)return Response.json({error:'Workspace is too large; export and archive older records.'},{status:413});
 let body;try{body=JSON.parse(raw)}catch{return Response.json({error:'Invalid JSON'},{status:400})}
 const {data,revision}=body;
 if(!Number.isInteger(revision)||!data||data.project?.name!=='Athanor'||!['tasks','decisions','history'].every(k=>Array.isArray(data[k])))return Response.json({error:'Invalid workspace'},{status:400});
 const r=await env.DB.prepare('INSERT INTO workspaces (owner,payload,revision) VALUES (?,?,1) ON CONFLICT(owner) DO UPDATE SET payload=excluded.payload, revision=workspaces.revision+1 WHERE workspaces.revision=?').bind(owner,JSON.stringify(data),revision).run();
 if(!r.meta.changes)return Response.json({error:'This workspace changed in another tab. Reload before saving again.'},{status:409});
 return Response.json({revision:revision+1});
}
