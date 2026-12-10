/* X11 native QA helper: send the same WM_DELETE_WINDOW client message a window manager sends. */
#include <X11/Xlib.h>
#include <stdlib.h>
#include <stdio.h>
#include <string.h>
int main(int argc, char **argv) {
    if (argc != 2) return 2;
    Display *d = XOpenDisplay(NULL);
    if (!d) return 3;
    Window w = strtoul(argv[1], NULL, 0);
    XEvent event;
    memset(&event, 0, sizeof(event));
    event.xclient.type = ClientMessage;
    event.xclient.display = d;
    event.xclient.window = w;
    event.xclient.message_type = XInternAtom(d, "WM_PROTOCOLS", False);
    event.xclient.format = 32;
    event.xclient.data.l[0] = XInternAtom(d, "WM_DELETE_WINDOW", False);
    event.xclient.data.l[1] = CurrentTime;
    int sent = XSendEvent(d, w, False, NoEventMask, &event);
    XSync(d, False);
    XCloseDisplay(d);
    if (!sent) { fputs("WM_DELETE_WINDOW send failed\n", stderr); return 4; }
    return 0;
}
