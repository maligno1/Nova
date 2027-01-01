#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <sys/stat.h>
#include <unistd.h>

#include <wayland-client.h>
#include "xdg-shell-client-protocol.h"

struct test_client {
    struct wl_display *display;
    struct wl_compositor *compositor;
    struct wl_shm *shm;
    struct xdg_wm_base *wm_base;
    struct wl_seat *seat;
    struct wl_pointer *pointer;
    struct wl_keyboard *keyboard;
    struct wl_surface *surface;
    struct xdg_surface *xdg_surface;
    struct xdg_toplevel *toplevel;
    int configured;
    int pointer_pressed;
    int key_pressed;
    int close_requested;
};

static void registry_global(void *data, struct wl_registry *registry,
                            uint32_t name, const char *interface,
                            uint32_t version) {
    struct test_client *client = data;
    if (strcmp(interface, wl_compositor_interface.name) == 0) {
        client->compositor = wl_registry_bind(registry, name,
            &wl_compositor_interface, version < 4 ? version : 4);
    } else if (strcmp(interface, wl_shm_interface.name) == 0) {
        client->shm = wl_registry_bind(registry, name, &wl_shm_interface, 1);
    } else if (strcmp(interface, wl_seat_interface.name) == 0) {
        client->seat = wl_registry_bind(registry, name, &wl_seat_interface,
            version < 5 ? version : 5);
    } else if (strcmp(interface, xdg_wm_base_interface.name) == 0) {
        client->wm_base = wl_registry_bind(registry, name,
            &xdg_wm_base_interface, 1);
    }
}
static void registry_remove(void *data, struct wl_registry *registry,
                            uint32_t name) {
    (void)data; (void)registry; (void)name;
}
static const struct wl_registry_listener registry_listener = {
    .global = registry_global, .global_remove = registry_remove
};

static void pointer_enter(void *data, struct wl_pointer *pointer, uint32_t serial,
                          struct wl_surface *surface, wl_fixed_t sx, wl_fixed_t sy) {
    (void)data; (void)pointer; (void)serial; (void)surface; (void)sx; (void)sy;
}
static void pointer_leave(void *data, struct wl_pointer *pointer, uint32_t serial,
                          struct wl_surface *surface) {
    (void)data; (void)pointer; (void)serial; (void)surface;
}
static void pointer_motion(void *data, struct wl_pointer *pointer, uint32_t time,
                           wl_fixed_t sx, wl_fixed_t sy) {
    (void)data; (void)pointer; (void)time; (void)sx; (void)sy;
}
static void pointer_button(void *data, struct wl_pointer *pointer, uint32_t serial,
                           uint32_t time, uint32_t button, uint32_t state) {
    (void)pointer; (void)serial; (void)time; (void)button;
    struct test_client *client = data;
    if (state == WL_POINTER_BUTTON_STATE_PRESSED)
        client->pointer_pressed = 1;
}
static void pointer_axis(void *data, struct wl_pointer *pointer, uint32_t time,
                         uint32_t axis, wl_fixed_t value) {
    (void)data; (void)pointer; (void)time; (void)axis; (void)value;
}
static void pointer_frame(void *data, struct wl_pointer *pointer) {
    (void)data; (void)pointer;
}
static void pointer_axis_source(void *data, struct wl_pointer *pointer, uint32_t source) {
    (void)data; (void)pointer; (void)source;
}
static void pointer_axis_stop(void *data, struct wl_pointer *pointer, uint32_t time,
                              uint32_t axis) {
    (void)data; (void)pointer; (void)time; (void)axis;
}
static void pointer_axis_discrete(void *data, struct wl_pointer *pointer, uint32_t axis,
                                  int32_t discrete) {
    (void)data; (void)pointer; (void)axis; (void)discrete;
}
static void pointer_axis_value120(void *data, struct wl_pointer *pointer, uint32_t axis,
                                  int32_t value120) {
    (void)data; (void)pointer; (void)axis; (void)value120;
}
static void pointer_axis_relative_direction(void *data, struct wl_pointer *pointer,
                                            uint32_t axis, uint32_t direction) {
    (void)data; (void)pointer; (void)axis; (void)direction;
}
static const struct wl_pointer_listener pointer_listener = {
    .enter = pointer_enter, .leave = pointer_leave, .motion = pointer_motion,
    .button = pointer_button, .axis = pointer_axis, .frame = pointer_frame,
    .axis_source = pointer_axis_source, .axis_stop = pointer_axis_stop,
    .axis_discrete = pointer_axis_discrete, .axis_value120 = pointer_axis_value120,
    .axis_relative_direction = pointer_axis_relative_direction
};
static void keyboard_keymap(void *data, struct wl_keyboard *keyboard, uint32_t format, int32_t fd, uint32_t size) {
    (void)data; (void)keyboard; (void)format; (void)size; close(fd);
}
static void keyboard_enter(void *data, struct wl_keyboard *keyboard, uint32_t serial, struct wl_surface *surface, struct wl_array *keys) {
    (void)data; (void)keyboard; (void)serial; (void)surface; (void)keys;
}
static void keyboard_leave(void *data, struct wl_keyboard *keyboard, uint32_t serial, struct wl_surface *surface) {
    (void)data; (void)keyboard; (void)serial; (void)surface;
}
static void keyboard_key(void *data, struct wl_keyboard *keyboard, uint32_t serial, uint32_t time, uint32_t key, uint32_t state) {
    (void)keyboard; (void)serial; (void)time; (void)key;
    struct test_client *client = data;
    if (state == WL_KEYBOARD_KEY_STATE_PRESSED) client->key_pressed = 1;
}
static void keyboard_modifiers(void *data, struct wl_keyboard *keyboard, uint32_t serial, uint32_t depressed, uint32_t latched, uint32_t locked, uint32_t group) {
    (void)data; (void)keyboard; (void)serial; (void)depressed; (void)latched; (void)locked; (void)group;
}
static void keyboard_repeat_info(void *data, struct wl_keyboard *keyboard, int32_t rate, int32_t delay) {
    (void)data; (void)keyboard; (void)rate; (void)delay;
}
static const struct wl_keyboard_listener keyboard_listener = {
    .keymap = keyboard_keymap, .enter = keyboard_enter, .leave = keyboard_leave,
    .key = keyboard_key, .modifiers = keyboard_modifiers, .repeat_info = keyboard_repeat_info
};
static void seat_capabilities(void *data, struct wl_seat *seat, uint32_t capabilities) {
    struct test_client *client = data;
    if ((capabilities & WL_SEAT_CAPABILITY_KEYBOARD) && !client->keyboard) {
        client->keyboard = wl_seat_get_keyboard(seat);
        wl_keyboard_add_listener(client->keyboard, &keyboard_listener, client);
    }
    if ((capabilities & WL_SEAT_CAPABILITY_POINTER) && !client->pointer) {
        client->pointer = wl_seat_get_pointer(seat);
        wl_pointer_add_listener(client->pointer, &pointer_listener, client);
    }
}
static void seat_name(void *data, struct wl_seat *seat, const char *name) {
    (void)data; (void)seat; (void)name;
}
static const struct wl_seat_listener seat_listener = {
    .capabilities = seat_capabilities, .name = seat_name
};

static void wm_ping(void *data, struct xdg_wm_base *wm_base, uint32_t serial) {
    (void)data;
    xdg_wm_base_pong(wm_base, serial);
}
static const struct xdg_wm_base_listener wm_listener = { .ping = wm_ping };

static void surface_configure(void *data, struct xdg_surface *surface,
                              uint32_t serial) {
    struct test_client *client = data;
    xdg_surface_ack_configure(surface, serial);
    client->configured = 1;
}
static const struct xdg_surface_listener xdg_surface_listener = {
    .configure = surface_configure
};
static void toplevel_configure(void *data, struct xdg_toplevel *toplevel,
                               int32_t width, int32_t height,
                               struct wl_array *states) {
    (void)data; (void)toplevel; (void)width; (void)height; (void)states;
}
static void toplevel_close(void *data, struct xdg_toplevel *toplevel) {
    (void)toplevel;
    struct test_client *client = data;
    client->close_requested = 1;
}
static const struct xdg_toplevel_listener toplevel_listener = {
    .configure = toplevel_configure, .close = toplevel_close
};

static int create_shm_file(size_t size) {
    char name[] = "/tmp/nova-shm-XXXXXX";
    int fd = mkstemp(name);
    if (fd < 0) return -1;
    unlink(name);
    if (ftruncate(fd, (off_t)size) < 0) {
        close(fd);
        return -1;
    }
    return fd;
}

int main(void) {
    struct test_client client = {0};
    client.display = wl_display_connect(NULL);
    if (!client.display) {
        fprintf(stderr, "cannot connect to NOVA Wayland display: %s\n",
                strerror(errno));
        return 1;
    }

    struct wl_registry *registry = wl_display_get_registry(client.display);
    wl_registry_add_listener(registry, &registry_listener, &client);
    if (wl_display_roundtrip(client.display) < 0 ||
        !client.compositor || !client.shm || !client.seat || !client.wm_base) {
        fprintf(stderr, "required compositor, shm or xdg-shell global missing\n");
        return 2;
    }
    xdg_wm_base_add_listener(client.wm_base, &wm_listener, &client);
    wl_seat_add_listener(client.seat, &seat_listener, &client);
    if (wl_display_roundtrip(client.display) < 0 || !client.pointer || !client.keyboard) {
        fprintf(stderr, "NOVA seat did not advertise pointer and keyboard capabilities\\n");
        return 8;
    }

    client.surface = wl_compositor_create_surface(client.compositor);
    client.xdg_surface = xdg_wm_base_get_xdg_surface(client.wm_base,
                                                      client.surface);
    xdg_surface_add_listener(client.xdg_surface, &xdg_surface_listener, &client);
    client.toplevel = xdg_surface_get_toplevel(client.xdg_surface);
    xdg_toplevel_add_listener(client.toplevel, &toplevel_listener, &client);
    xdg_toplevel_set_title(client.toplevel, "NOVA integration test");
    wl_surface_commit(client.surface);

    for (int i = 0; i < 20 && !client.configured; ++i) {
        if (wl_display_roundtrip(client.display) < 0) {
            fprintf(stderr, "connection failed waiting for xdg configure\n");
            return 3;
        }
    }
    if (!client.configured) {
        fprintf(stderr, "NOVA did not configure the xdg toplevel\n");
        return 4;
    }

    const int width = 320, height = 200;
    const int stride = width * 4;
    const size_t size = (size_t)stride * (size_t)height;
    int fd = create_shm_file(size);
    if (fd < 0) {
        perror("create shm file");
        return 5;
    }
    uint32_t *pixels = mmap(NULL, size, PROT_READ | PROT_WRITE, MAP_SHARED, fd, 0);
    if (pixels == MAP_FAILED) {
        perror("mmap");
        close(fd);
        return 6;
    }
    for (size_t i = 0; i < size / sizeof(*pixels); ++i)
        pixels[i] = 0xff2878d0u;

    struct wl_shm_pool *pool = wl_shm_create_pool(client.shm, fd, (int)size);
    struct wl_buffer *buffer = wl_shm_pool_create_buffer(pool, 0, width, height,
        stride, WL_SHM_FORMAT_XRGB8888);
    wl_surface_attach(client.surface, buffer, 0, 0);
    wl_surface_damage_buffer(client.surface, 0, 0, width, height);
    wl_surface_commit(client.surface);
    if (wl_display_roundtrip(client.display) < 0) {
        fprintf(stderr, "failed to commit test surface buffer\n");
        return 7;
    }

    puts("NOVA_TEST_CLIENT_CONFIGURED");
    fflush(stdout);
    while (!client.pointer_pressed) {
        if (wl_display_dispatch(client.display) < 0) {
            fprintf(stderr, "Wayland connection closed before pointer input arrived\\n");
            return 9;
        }
    }
    puts("NOVA_TEST_POINTER_BUTTON");
    fflush(stdout);
    while (!client.key_pressed) {
        if (wl_display_dispatch(client.display) < 0) {
            fprintf(stderr, "Wayland connection closed before keyboard input arrived\\n");
            return 10;
        }
    }
    puts("NOVA_TEST_KEYBOARD_KEY");
    fflush(stdout);

    if (getenv("NOVA_TEST_WAIT_CLOSE") != NULL) {
        while (!client.close_requested) {
            if (wl_display_dispatch(client.display) < 0) {
                fprintf(stderr, "Wayland connection closed before xdg close request arrived\\n");
                return 11;
            }
        }
        puts("NOVA_TEST_TOPLEVEL_CLOSE");
        fflush(stdout);
    }

    wl_buffer_destroy(buffer);
    wl_shm_pool_destroy(pool);
    munmap(pixels, size);
    close(fd);
    wl_keyboard_destroy(client.keyboard);
    wl_pointer_destroy(client.pointer);
    wl_seat_destroy(client.seat);
    xdg_toplevel_destroy(client.toplevel);
    xdg_surface_destroy(client.xdg_surface);
    wl_surface_destroy(client.surface);
    xdg_wm_base_destroy(client.wm_base);
    wl_shm_destroy(client.shm);
    wl_compositor_destroy(client.compositor);
    wl_registry_destroy(registry);
    wl_display_flush(client.display);
    wl_display_disconnect(client.display);
    return 0;
}
