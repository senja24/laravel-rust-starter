import { useEditorState, type Editor } from '@tiptap/react';
import { Fragment } from 'react';

import { groupOf, toolbarItems, type ToolbarState } from '@/components/admin/editor-toolbar-items';
import { Button } from '@/components/ui/button';
import { Separator } from '@/components/ui/separator';
import { Toggle } from '@/components/ui/toggle';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { useT } from '@/i18n';

export default function EditorToolbar({ editor }: { editor: Editor | null }) {
    const t = useT();

    const state = useEditorState<ToolbarState | null>({
        editor,
        selector: ({ editor: current }) =>
            current
                ? {
                      bold: current.isActive('bold'),
                      italic: current.isActive('italic'),
                      underline: current.isActive('underline'),
                      strike: current.isActive('strike'),
                      h2: current.isActive('heading', { level: 2 }),
                      h3: current.isActive('heading', { level: 3 }),
                      h4: current.isActive('heading', { level: 4 }),
                      bulletList: current.isActive('bulletList'),
                      orderedList: current.isActive('orderedList'),
                      blockquote: current.isActive('blockquote'),
                      code: current.isActive('code'),
                      codeBlock: current.isActive('codeBlock'),
                      link: current.isActive('link'),
                      canUndo: current.can().undo(),
                      canRedo: current.can().redo(),
                  }
                : null,
    });

    return (
        <div
            role="group"
            aria-label={t('admin.editor.toolbar')}
            className="flex flex-wrap items-center gap-1 border-b border-input bg-muted/40 p-1.5"
        >
            {toolbarItems.map((item, index) => {
                const Icon = item.icon;
                const pressed = item.pressed ? (state?.[item.pressed] ?? false) : undefined;
                const enabled = item.enabled ? (state?.[item.enabled] ?? false) : editor !== null;
                const label = t(item.label);
                const startsGroup =
                    index > 0 && groupOf[item.label] !== groupOf[toolbarItems[index - 1]?.label ?? item.label];
                const run = () => {
                    if (editor) {
                        item.run(editor, t);
                    }
                };

                return (
                    <Fragment key={item.label}>
                        {startsGroup && <Separator orientation="vertical" className="mx-1 h-5" />}
                        <Tooltip>
                            <TooltipTrigger asChild>
                                {pressed === undefined ? (
                                    <Button
                                        type="button"
                                        size="icon-sm"
                                        variant="ghost"
                                        aria-label={label}
                                        disabled={!enabled}
                                        onClick={run}
                                    >
                                        <Icon />
                                    </Button>
                                ) : (
                                    <Toggle
                                        size="sm"
                                        aria-label={label}
                                        pressed={pressed}
                                        disabled={!enabled}
                                        onPressedChange={run}
                                    >
                                        <Icon />
                                    </Toggle>
                                )}
                            </TooltipTrigger>
                            <TooltipContent>{label}</TooltipContent>
                        </Tooltip>
                    </Fragment>
                );
            })}
        </div>
    );
}
