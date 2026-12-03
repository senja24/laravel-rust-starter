import Section from '@/components/landing/Section';
import { Accordion, AccordionContent, AccordionItem, AccordionTrigger } from '@/components/ui/accordion';
import { Card, CardContent } from '@/components/ui/card';
import { useT, type TKey } from '@/i18n';

const items: { q: TKey; a: TKey }[] = [
    { q: 'landing.faq.q1', a: 'landing.faq.a1' },
    { q: 'landing.faq.q2', a: 'landing.faq.a2' },
    { q: 'landing.faq.q3', a: 'landing.faq.a3' },
    { q: 'landing.faq.q4', a: 'landing.faq.a4' },
    { q: 'landing.faq.q5', a: 'landing.faq.a5' },
];

export default function Faq() {
    const t = useT();

    return (
        <Section id="faq" title={t('landing.faq.title')}>
            <Card className="py-0 [--card-spacing:--spacing(6)]">
                <CardContent>
                    <Accordion type="single" collapsible>
                        {items.map((item) => (
                            <AccordionItem key={item.q} value={item.q}>
                                <AccordionTrigger className="py-4 text-sm font-medium hover:no-underline">
                                    {t(item.q)}
                                </AccordionTrigger>
                                <AccordionContent className="text-sm text-muted-foreground">
                                    {t(item.a)}
                                </AccordionContent>
                            </AccordionItem>
                        ))}
                    </Accordion>
                </CardContent>
            </Card>
        </Section>
    );
}
