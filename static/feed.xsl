<?xml version="1.0" encoding="UTF-8"?>
<!--
  Browser view for kuzop.com feeds (atom.xml and rss.xml, TH and EN). DESIGN.md R3.2 (A).
  Feed readers ignore this stylesheet. Browsers that still run XSLT (Firefox) show this page;
  Chromium 149+ no longer runs XSLT and uses the second processing instruction, /feed.css (R3.2 B).
  Styles come from /feed.css (CSP style-src 'self'); /js/feed.js adds the copy button.
-->
<xsl:stylesheet version="1.0"
  xmlns:xsl="http://www.w3.org/1999/XSL/Transform"
  xmlns:atom="http://www.w3.org/2005/Atom"
  exclude-result-prefixes="atom">

  <xsl:output method="html" encoding="UTF-8" indent="no" doctype-system="about:legacy-compat"/>

  <xsl:variable name="lang">
    <xsl:choose>
      <xsl:when test="/atom:feed/@xml:lang"><xsl:value-of select="/atom:feed/@xml:lang"/></xsl:when>
      <xsl:when test="/rss/channel/language"><xsl:value-of select="/rss/channel/language"/></xsl:when>
      <xsl:otherwise>th</xsl:otherwise>
    </xsl:choose>
  </xsl:variable>
  <xsl:variable name="th" select="starts-with($lang, 'th')"/>
  <xsl:variable name="site-title" select="/atom:feed/atom:title | /rss/channel/title"/>
  <xsl:variable name="home" select="/atom:feed/atom:link[@rel='alternate']/@href | /rss/channel/link"/>
  <xsl:variable name="self" select="/atom:feed/atom:link[@rel='self']/@href | /rss/channel/atom:link[@rel='self']/@href"/>

  <xsl:template match="/">
    <html lang="{$lang}">
      <head>
        <meta charset="utf-8"/>
        <meta name="viewport" content="width=device-width, initial-scale=1"/>
        <meta name="robots" content="noindex"/>
        <meta name="color-scheme" content="light dark"/>
        <title>
          <xsl:choose>
            <xsl:when test="$th">ฟีด <xsl:value-of select="$site-title"/></xsl:when>
            <xsl:otherwise><xsl:value-of select="$site-title"/> feed</xsl:otherwise>
          </xsl:choose>
        </title>
        <link rel="stylesheet" href="/feed.css"/>
        <script defer="defer" src="/js/feed.js"></script>
      </head>
      <body class="fx">
        <header class="fx-top">
          <a class="fx-wordmark" href="{$home}"><xsl:value-of select="$site-title"/></a>
        </header>
        <main class="fx-main">
          <section class="fx-explain">
            <xsl:choose>
              <xsl:when test="$th">
                <xsl:call-template name="explain-th"><xsl:with-param name="tag" select="'h1'"/></xsl:call-template>
                <xsl:call-template name="explain-en"><xsl:with-param name="tag" select="'p'"/></xsl:call-template>
              </xsl:when>
              <xsl:otherwise>
                <xsl:call-template name="explain-en"><xsl:with-param name="tag" select="'h1'"/></xsl:call-template>
                <xsl:call-template name="explain-th"><xsl:with-param name="tag" select="'p'"/></xsl:call-template>
              </xsl:otherwise>
            </xsl:choose>
            <div class="fx-copy">
              <input class="fx-url" type="text" readonly="readonly" value="{$self}" aria-label="Feed URL"/>
              <button class="fx-btn" type="button" hidden="hidden" data-done="คัดลอกแล้ว / Copied">คัดลอก / Copy</button>
            </div>
          </section>

          <ol class="fx-list">
            <xsl:apply-templates select="/atom:feed/atom:entry | /rss/channel/item"/>
          </ol>
        </main>
        <footer class="fx-foot">
          <a href="{$home}">กลับไปที่ kuzop.com / Back to kuzop.com</a>
        </footer>
      </body>
    </html>
  </xsl:template>

  <xsl:template name="explain-th">
    <xsl:param name="tag"/>
    <div lang="th">
      <xsl:element name="{$tag}"><xsl:attribute name="class">fx-h</xsl:attribute>นี่คือฟีด (RSS/Atom)</xsl:element>
      <p>คัดลอก URL ด้านล่างไปวางในแอปอ่านฟีด เช่น Feedly, Inoreader หรือ NetNewsWire เพื่อรับบทความใหม่อัตโนมัติ</p>
    </div>
  </xsl:template>

  <xsl:template name="explain-en">
    <xsl:param name="tag"/>
    <div lang="en">
      <xsl:element name="{$tag}"><xsl:attribute name="class">fx-h</xsl:attribute>This is a feed (RSS/Atom)</xsl:element>
      <p>Copy the URL below into your feed reader (Feedly, Inoreader, NetNewsWire...) to get new stories automatically.</p>
    </div>
  </xsl:template>

  <xsl:template match="atom:entry">
    <li lang="{@xml:lang}">
      <a class="fx-title" href="{atom:link[@rel='alternate']/@href}"><xsl:value-of select="atom:title"/></a>
      <p class="fx-meta"><time datetime="{atom:published}"><xsl:value-of select="substring(atom:published, 1, 10)"/></time></p>
      <xsl:if test="atom:summary">
        <p class="fx-summary"><xsl:value-of select="atom:summary"/></p>
      </xsl:if>
    </li>
  </xsl:template>

  <xsl:template match="item">
    <li lang="{$lang}">
      <a class="fx-title" href="{link}"><xsl:value-of select="title"/></a>
      <!-- RFC 822 "Sun, 20 Dec 2026 18:37:34 +0000" -> "20 Dec 2026" -->
      <p class="fx-meta"><xsl:value-of select="substring(pubDate, 6, 11)"/></p>
    </li>
  </xsl:template>
</xsl:stylesheet>
