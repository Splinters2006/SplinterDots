#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <wayland-client.h>

#include "river-libinput-config.h"

struct settings {
    struct river_libinput_config_v1 *config;
    uint32_t state;
    unsigned applied;
    unsigned failed;
};

struct device {
    struct device *next;
    struct settings *settings;
    bool natural_scroll;
    bool touchpad;
};

static struct device *devices;

static int result_event(const void *implementation, void *target, uint32_t opcode,
                        const struct wl_message *message, union wl_argument *args)
{
    (void)implementation;
    (void)opcode;
    (void)args;
    struct wl_proxy *proxy = target;
    struct settings *settings = wl_proxy_get_user_data(proxy);
    if (strcmp(message->name, "success") == 0)
        settings->applied++;
    else
        settings->failed++;
    wl_proxy_destroy(proxy);
    return 0;
}

static int device_event(const void *implementation, void *target, uint32_t opcode,
                        const struct wl_message *message, union wl_argument *args)
{
    (void)implementation;
    (void)opcode;
    struct wl_proxy *proxy = target;
    struct device *device = wl_proxy_get_user_data(proxy);
    if (strcmp(message->name, "natural_scroll_support") == 0) {
        device->natural_scroll = args[0].i != 0;
    } else if (strcmp(message->name, "scroll_method_support") == 0) {
        const uint32_t touchpad_methods = RIVER_LIBINPUT_DEVICE_V1_SCROLL_METHODS_TWO_FINGER |
                                         RIVER_LIBINPUT_DEVICE_V1_SCROLL_METHODS_EDGE;
        device->touchpad = (args[0].u & touchpad_methods) != 0;
    } else if (strcmp(message->name, "done") == 0 && device->natural_scroll && device->touchpad) {
        struct river_libinput_result_v1 *result = river_libinput_device_v1_set_natural_scroll(
            (struct river_libinput_device_v1 *)proxy, device->settings->state);
        if (result == NULL)
            return -1;
        device->touchpad = false;
        return wl_proxy_add_dispatcher((struct wl_proxy *)result, result_event, NULL, device->settings);
    }
    return 0;
}

static void libinput_device(void *data, struct river_libinput_config_v1 *config,
                            struct river_libinput_device_v1 *input)
{
    (void)config;
    struct device *device = calloc(1, sizeof(*device));
    if (device == NULL) {
        fputs("Could not track River input device.\n", stderr);
        exit(EXIT_FAILURE);
    }
    device->settings = data;
    device->next = devices;
    devices = device;
    wl_proxy_add_dispatcher((struct wl_proxy *)input, device_event, NULL, device);
}

static void finished(void *data, struct river_libinput_config_v1 *config)
{
    (void)data;
    river_libinput_config_v1_destroy(config);
}

static const struct river_libinput_config_v1_listener config_listener = {
    .finished = finished,
    .libinput_device = libinput_device,
};

static void global(void *data, struct wl_registry *registry, uint32_t name,
                   const char *interface, uint32_t version)
{
    struct settings *settings = data;
    if (strcmp(interface, river_libinput_config_v1_interface.name) != 0 || version < 2)
        return;
    settings->config = wl_registry_bind(registry, name, &river_libinput_config_v1_interface, 2);
    river_libinput_config_v1_add_listener(settings->config, &config_listener, settings);
}

static void removed(void *data, struct wl_registry *registry, uint32_t name)
{
    (void)data;
    (void)registry;
    (void)name;
}

static const struct wl_registry_listener registry_listener = {
    .global = global,
    .global_remove = removed,
};

int main(int argc, char **argv)
{
    if (argc != 2 || (strcmp(argv[1], "enabled") != 0 && strcmp(argv[1], "disabled") != 0)) {
        fputs("Usage: touchpad-scroll {enabled|disabled}\n", stderr);
        return EXIT_FAILURE;
    }
    struct settings settings = {
        .state = strcmp(argv[1], "enabled") == 0
            ? RIVER_LIBINPUT_DEVICE_V1_NATURAL_SCROLL_STATE_ENABLED
            : RIVER_LIBINPUT_DEVICE_V1_NATURAL_SCROLL_STATE_DISABLED,
    };
    struct wl_display *display = wl_display_connect(NULL);
    if (display == NULL) {
        fputs("Run touchpad-scroll from the River session.\n", stderr);
        return EXIT_FAILURE;
    }
    struct wl_registry *registry = wl_display_get_registry(display);
    wl_registry_add_listener(registry, &registry_listener, &settings);
    int status = EXIT_FAILURE;
    if (wl_display_roundtrip(display) < 0 || settings.config == NULL) {
        fputs("River libinput configuration protocol v2 is unavailable.\n", stderr);
    } else if (wl_display_roundtrip(display) < 0 || wl_display_roundtrip(display) < 0) {
        fputs("Could not apply the touchpad setting.\n", stderr);
    } else if (settings.failed != 0 || settings.applied == 0) {
        fputs("River did not confirm natural scrolling on a touchpad.\n", stderr);
    } else {
        printf("Touchpad natural scrolling %s on %u device(s).\n", argv[1], settings.applied);
        status = EXIT_SUCCESS;
    }
    wl_display_disconnect(display);
    while (devices != NULL) {
        struct device *device = devices;
        devices = device->next;
        free(device);
    }
    return status;
}
