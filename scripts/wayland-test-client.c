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
    struct wl_surface *surface;
    struct xdg_surface *xdg_surface;
    struct xdg_toplevel *toplevel;
    int configured;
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
    (void)data; (void)toplevel;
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
        !client.compositor || !client.shm || !client.wm_base) {
        fprintf(stderr, "required compositor, shm or xdg-shell global missing\n");
        return 2;
    }
    xdg_wm_base_add_listener(client.wm_base, &wm_listener, &client);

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

    wl_buffer_destroy(buffer);
    wl_shm_pool_destroy(pool);
    munmap(pixels, size);
    close(fd);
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
