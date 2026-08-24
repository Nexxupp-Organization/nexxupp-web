// Next.js components for the Nexxupp platform.
//
// Each widget in this folder is a client component that wraps a React
// implementation with wc-bridge's defineReactComponentSafe, so the Leptos
// frontends can embed it as a <rx-*> custom element:
//
//   <script src="/wc/<widget>.js"></script>
//   <rx-widget ...></rx-widget>
//
// Widgets land in public/wc/ after `npm run build`.