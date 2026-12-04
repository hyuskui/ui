import type { Metadata } from "next";
import { Geist, Geist_Mono } from "next/font/google";
import Script from "next/script";

import { SiteFooter } from "@/components/site-footer";
import { SiteHeader } from "@/components/site-header";
import { ThemeProvider } from "@/components/theme-provider";
import { headline, ogImageUrl, siteName, siteUrl, tagline } from "@/lib/metadata";

import "./globals.css";

const geistSans = Geist({ variable: "--font-geist-sans", subsets: ["latin"] });
const geistMono = Geist_Mono({ variable: "--font-geist-mono", subsets: ["latin"] });

const homeTitle = `${siteName} - ${headline}`;
const homeImage = { url: ogImageUrl(headline, tagline), width: 1200, height: 630, alt: headline };

export const metadata: Metadata = {
  metadataBase: new URL(siteUrl),
  title: { default: homeTitle, template: `%s - ${siteName}` },
  description: tagline,
  openGraph: { title: homeTitle, description: tagline, url: "/", siteName, type: "website", images: [homeImage] },
  twitter: { card: "summary_large_image", title: homeTitle, description: tagline, images: [homeImage.url] },
  other: { "google-adsense-account": "ca-pub-1467530008981019" },
};

export default function RootLayout({ children }: LayoutProps<"/">) {
  return (
    <html
      lang="en"
      suppressHydrationWarning
      className={`${geistSans.variable} ${geistMono.variable} h-full antialiased`}
    >
      <body className="flex min-h-full flex-col">
        <ThemeProvider>
          <SiteHeader />
          <div className="flex-1">{children}</div>
          <SiteFooter />
        </ThemeProvider>
        {/* Google AdSense: Auto ads place the units; which formats run is set in the AdSense dashboard. */}
        <Script
          async
          src="https://pagead2.googlesyndication.com/pagead/js/adsbygoogle.js?client=ca-pub-1467530008981019"
          crossOrigin="anonymous"
          strategy="afterInteractive"
        />
      </body>
    </html>
  );
}
