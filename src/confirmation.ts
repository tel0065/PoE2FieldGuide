/** Explicit, default-safe confirmation; never falls back to window.confirm. */
export type Confirmation = { title: string; message: string; approve: string };
let active = false;

export function confirmAction(options: Confirmation, doc: Document = document): Promise<boolean> {
  if (active) return Promise.resolve(false);
  const dialog = doc.createElement('dialog');
  if (typeof dialog.showModal !== 'function') return Promise.resolve(false);
  active = true;
  const previous = doc.activeElement;
  dialog.className = 'confirmation-dialog';
  dialog.setAttribute('aria-labelledby', 'confirmation-title');
  dialog.setAttribute('aria-describedby', 'confirmation-message');
  const title = doc.createElement('h2');
  title.id = 'confirmation-title';
  title.textContent = options.title;
  const message = doc.createElement('p');
  message.id = 'confirmation-message';
  message.textContent = options.message;
  const actions = doc.createElement('div');
  actions.className = 'confirmation-actions';
  const cancel = doc.createElement('button');
  cancel.type = 'button';
  cancel.textContent = 'Cancel';
  cancel.autofocus = true;
  const approve = doc.createElement('button');
  approve.type = 'button';
  approve.className = 'confirmation-approve';
  approve.textContent = options.approve;
  actions.append(cancel, approve);
  dialog.append(title, message, actions);

  return new Promise<boolean>(resolve => {
    let settled = false;
    const finish = (accepted: boolean) => {
      if (settled) return;
      settled = true;
      try {
        if (dialog.open) dialog.close();
      } finally {
        dialog.remove();
        active = false;
        resolve(accepted);
        if (previous && previous.isConnected && typeof (previous as HTMLElement).focus === 'function') (previous as HTMLElement).focus();
      }
    };
    cancel.addEventListener('click', () => finish(false));
    approve.addEventListener('click', () => finish(true));
    dialog.addEventListener('cancel', event => { event.preventDefault(); finish(false); });
    dialog.addEventListener('close', () => finish(false));
    try {
      doc.body.append(dialog);
      dialog.showModal();
      cancel.focus();
    } catch {
      finish(false);
    }
  });
}
