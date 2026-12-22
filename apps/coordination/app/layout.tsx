import type { Metadata } from 'next';
import './globals.css';
export const metadata:Metadata={title:'Athanor · Project workspace',description:'Coordinate parallel work, agent handoffs, reviews and decisions.'};
export default function RootLayout({children}:Readonly<{children:React.ReactNode}>){return <html lang="en"><body>{children}</body></html>}
