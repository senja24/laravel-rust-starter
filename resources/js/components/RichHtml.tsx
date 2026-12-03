/** Renders server-sanitized `body_html` only. Never pass unsanitized or client-side HTML here. */
export default function RichHtml({ html }: { html: string }) {
    return <div className="rich-html" dangerouslySetInnerHTML={{ __html: html }} />;
}
