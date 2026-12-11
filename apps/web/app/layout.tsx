import type { Metadata } from 'next';
import './style.css';
export const metadata: Metadata = { title: 'Provenance Studio', description: 'Publish with proof.' };
export default function RootLayout({ children }: Readonly<{ children: React.ReactNode }>) { return <html lang="en"><body>{children}</body></html>; }
