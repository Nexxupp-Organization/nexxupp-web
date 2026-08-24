declare namespace React {
  namespace JSX {
    interface IntrinsicElements {
      "rx-button": React.DetailedHTMLProps<
        React.HTMLAttributes<HTMLElement> & { label?: string },
        HTMLElement
      >;
    }
  }
}