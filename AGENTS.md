# Icon Foundry Agent Rules

## Scope

- These rules apply to the entire repository.
- Treat this repository as an independent Tauri application, not as part of `agentic-workspace`.
- Preserve user-authored changes and unrelated worktree state.
- Do not create commits, tags, releases, or remote repositories unless the user explicitly requests them.

## Product Invariants

- The product name shown to users is `Icon Foundry`.
- The application converts one PNG, JPEG/JPG, or WebP image into a macOS `.icns` file and its source `.iconset` directory.
- Keep all image conversion local. Do not upload source images or generated icons to an external service.
- Use a centered square crop for non-square source images.
- Keep the master canvas at 1024×1024px.
- Keep the visible icon body at 824×824px with a 100px transparent margin on every side.
- Keep the rounded-corner radius at 185px unless the product specification and tests are intentionally updated together.
- Preserve supported source alpha channels and generate RGBA PNG output.
- Generate all 10 standard macOS iconset PNG files before invoking `/usr/bin/iconutil`.
- Produce both `{name}.icns` and `{name}.iconset` in the selected output directory.
- Only replace the exact output paths derived from the normalized bundle name. Do not delete unrelated files in the output directory.
- If any product invariant changes, update `README.md`, relevant files under `docs`, and automated tests in the same change.

## Frontend Architecture

- Write frontend code under `src` using Feature-Sliced Design.
- Keep application composition and global setup in `src/app`.
- Put screen-level UI in `src/pages`.
- Put user actions and business interactions in `src/features`.
- Put icon-job models, API adapters, and domain-specific frontend helpers in `src/entities`.
- Put cross-domain utilities and reusable UI primitives in `src/shared`.
- Use the `@/` alias for imports across slices. Use relative imports only within the same small module when clearer.
- Keep Tauri `invoke`, dialog, and native window APIs out of presentational components.
- Keep native drag-and-drop subscription and conversion orchestration in feature model code.
- Presentational components must accept state and callbacks through props so they remain testable and reusable.

## Frontend Design

- Preserve the industrial, precision-tool visual direction: graphite surfaces, restrained orange accents, mono metadata, and strong typographic hierarchy.
- Avoid generic dashboard layouts, decorative gradients without purpose, and unrelated visual styles.
- Maintain usable layouts at the configured 900×650 minimum window size.
- Provide visible idle, ready, building, success, error, drag-over, disabled, hover, and focus states where applicable.
- Keep all interactive controls keyboard-accessible and give icon-only controls an accessible name.
- Respect `prefers-reduced-motion` for nonessential animation.
- Register reusable components in Storybook using atomic design categories:
  - `Atomic Design/Atoms`
  - `Atomic Design/Molecules`
  - `Atomic Design/Organisms`
  - `Atomic Design/Pages`

## Tauri Backend Architecture

- Write Tauri backend code under `src-tauri/src` using hexagonal architecture.
- Keep pure domain models, validation rules, constants, and errors in `domain`.
- Keep use-case orchestration and business rules in `application`.
- Keep outbound adapter contracts in `ports`.
- Keep image decoding, resizing, filesystem access, and macOS command execution in `infrastructure`.
- Keep Tauri commands and DTO boundary handling in `inbound`.
- Do not let `domain` depend on Tauri, filesystem APIs, process execution, or image encoding libraries.
- Do not put conversion or persistence logic directly in Tauri commands.
- Convert internal errors into user-readable command errors only at the inbound boundary.
- Keep macOS-specific behavior behind `cfg(target_os = "macos")` where practical.

## Image Processing

- Use the Rust `image` crate for decoding, crop, resize, alpha mask, and PNG output.
- Use Lanczos3 when resizing master and iconset images.
- Apply the rounded mask with antialiasing; corner pixels outside the mask must be transparent.
- Generate icon variants from the completed 1024px master instead of independently processing the source for each size.
- Keep the standard iconset filenames and dimensions synchronized with `ICON_FILES` and `README.md`.
- Treat an `iconutil` nonzero exit status as a failed conversion and surface its stderr when available.
- Validate input extension, source existence, output-directory existence, and normalized output name before writing files.

## Documentation

- Keep the root `README.md` as the product feature and specification reference.
- Store additional project documentation under `docs/*.md`.
- Use English file names for documentation files.
- Write documentation content in Korean.
- Use Mermaid charts for architecture, workflows, and nontrivial state transitions.
- Update user-facing instructions whenever commands, output paths, supported formats, or behavior changes.

## Testing and Quality

- Add or update frontend tests for reusable path, validation, and state helpers.
- Add or update Rust tests for domain validation and image-processing invariants.
- On macOS, retain an integration test that generates a real `.icns` through `iconutil`.
- Register new reusable UI components in Storybook and keep the static Storybook build passing.
- Before completing implementation work, run the relevant subset and preferably the full verification suite:

```bash
pnpm check-types
pnpm test
pnpm build
pnpm build-storybook
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml
pnpm tauri build
```

- Verify high-risk UI changes in the real Tauri window when a native app inspection tool is available.
- For conversion changes, verify both the `.iconset` contents and the resulting `.icns` file.

## File and Dependency Hygiene

- Use `apply_patch` for intentional source and documentation edits.
- Do not edit generated files under `dist`, `storybook-static`, `node_modules`, or `src-tauri/target`.
- Keep generated Tauri application icons under `src-tauri/icons` and their high-resolution source at `src-tauri/app-icon.png`.
- Prefer existing dependencies and platform tools before adding a new library.
- When adding a dependency, document why it belongs in the frontend or backend layer and keep lockfiles updated.
- Do not weaken Tauri capabilities or asset-protocol scope without explaining and testing the security impact.

## Naming and Style

- Use English identifiers, filenames, error messages, and UI copy unless localization is introduced deliberately.
- Use `camelCase` in TypeScript, `snake_case` in Rust functions and modules, and `PascalCase` for React components and Rust types.
- Prefer small cohesive modules over large multipurpose files.
- Name tests after observable behavior rather than implementation details.
