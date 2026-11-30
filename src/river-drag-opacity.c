// SPDX-License-Identifier: GPL-3.0-only
#define _POSIX_C_SOURCE 200809L
#define WLR_USE_UNSTABLE
#include <wlr/types/wlr_scene.h>

static void set_buffer_opacity(struct wlr_scene_buffer *buffer, int x, int y, void *data)
{
    (void)x;
    (void)y;
    wlr_scene_buffer_set_opacity(buffer, *(const float *)data);
}

void splinter_set_drag_opacity(struct wlr_scene_node *node, float opacity)
{
    wlr_scene_node_for_each_buffer(node, set_buffer_opacity, &opacity);
}
