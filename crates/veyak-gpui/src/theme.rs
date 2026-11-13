use gpui_kit::rgba;
use gpui_kit::rgb;
use gpui_kit::Rgba;

#[derive(Clone, Copy, Debug)]
pub struct VeyakTheme {
    pub bg: Rgba,
    pub panel: Rgba,
    pub panel_raised: Rgba,
    pub border: Rgba,
    pub border_muted: Rgba,
    pub text_primary: Rgba,
    pub text_secondary: Rgba,
    pub text_muted: Rgba,
    pub primary: Rgba,
    pub primary_hover: Rgba,
    pub success: Rgba,
    pub error: Rgba,
    pub warning: Rgba,
    pub transparent: Rgba,

    // Protocol & HTTP method badges
    pub method_get: Rgba,
    pub method_post: Rgba,
    pub method_put: Rgba,
    pub method_patch: Rgba,
    pub method_delete: Rgba,
    pub method_ws: Rgba,
    pub method_grpc: Rgba,
    pub method_graphql: Rgba,
}

impl Default for VeyakTheme {
    fn default() -> Self {
        Self::dark()
    }
}

impl VeyakTheme {
    pub fn dark() -> Self {
        Self {
            bg: rgb(0x0f0f11),
            panel: rgb(0x18181b),
            panel_raised: rgb(0x222226),
            border: rgb(0x2e2e33),
            border_muted: rgb(0x242428),
            text_primary: rgb(0xf4f4f5),
            text_secondary: rgb(0xa1a1aa),
            text_muted: rgb(0x71717a),
            primary: rgb(0x6366f1),       // Indigo-500
            primary_hover: rgb(0x4f46e5), // Indigo-600
            success: rgb(0x22c55e),       // Green-500
            error: rgb(0xef4444),         // Red-500
            warning: rgb(0xf59e0b),       // Amber-500
            transparent: rgba(0x00000000),

            method_get: rgb(0x22c55e),     // Green
            method_post: rgb(0xf97316),    // Orange
            method_put: rgb(0x3b82f6),     // Blue
            method_patch: rgb(0xa855f7),   // Purple
            method_delete: rgb(0xef4444),  // Red
            method_ws: rgb(0x06b6d4),      // Cyan
            method_grpc: rgb(0xec4899),    // Pink
            method_graphql: rgb(0xe11d48), // Rose
        }
    }

    pub fn method_color(&self, method: &str) -> Rgba {
        match method.to_uppercase().as_str() {
            "GET" => self.method_get,
            "POST" => self.method_post,
            "PUT" => self.method_put,
            "PATCH" => self.method_patch,
            "DELETE" => self.method_delete,
            "WS" | "WEBSOCKET" => self.method_ws,
            "GRPC" => self.method_grpc,
            "GRAPHQL" | "GQL" => self.method_graphql,
            _ => self.text_secondary,
        }
    }
}
