// Fixed-tree projection of the Neo.UI application pointer route for scalar AOT.
#pragma once
#include <cstddef>
#include <string>

enum class PointerKind { Pressed, Moved, Released };
using PointerHandler = bool (*)(std::string&, int, int);
struct PointerNode {
    int parent, left, top, width, height;
    bool interactive, button;
    PointerHandler handlers[3];
};

class PointerRoute {
    int capture = -1;
public:
    void cancel() { capture = -1; }

    template<std::size_t N>
    bool dispatch(const PointerNode (&nodes)[N], PointerKind kind, int x, int y,
                  bool buttonEnabled, std::string& text) {
        auto accepts = [&](int i) {
            return nodes[i].interactive && (!nodes[i].button || buttonEnabled);
        };
        int source = capture;
        if (kind == PointerKind::Pressed || source < 0) {
            source = -1;
            for (int i = int(N) - 1; i >= 0; --i) {
                int ancestor = i;
                while (ancestor >= 0) {
                    const auto& n = nodes[ancestor];
                    if (!accepts(ancestor) || x < n.left || x >= n.left + n.width ||
                        y < n.top || y >= n.top + n.height) break;
                    ancestor = n.parent;
                }
                if (ancestor < 0) { source = i; break; }
            }
        }
        if (kind == PointerKind::Pressed) capture = source;
        if (kind == PointerKind::Released) cancel();
        if (source < 0) return false;
        for (int i = source; i >= 0; i = nodes[i].parent) {
            if (!accepts(i)) { cancel(); return false; }
        }
        bool invoked = false;
        for (int i = source; i >= 0; i = nodes[i].parent) {
            if (auto handler = nodes[i].handlers[static_cast<int>(kind)]) {
                invoked = true;
                if (handler(text, x - nodes[source].left, y - nodes[source].top)) break;
            }
        }
        return invoked;
    }
};
