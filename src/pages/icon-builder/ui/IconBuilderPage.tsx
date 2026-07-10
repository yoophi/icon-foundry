import { Check, ChevronRight, FileImage, Hammer, Layers3, Sparkles } from "lucide-react";
import { DropZone } from "@/features/icon-conversion/ui/DropZone";
import { useIconConversion } from "@/features/icon-conversion/model/useIconConversion";
import { OutputDirectoryField } from "@/features/output-directory/ui/OutputDirectoryField";
import { compactPath } from "@/shared/lib/path";
import { Button } from "@/shared/ui/Button";

export function IconBuilderPage() {
  const conversion = useIconConversion();

  return (
    <main className="foundry-shell">
      <div className="atmosphere atmosphere--one" />
      <div className="atmosphere atmosphere--two" />

      <header className="topbar">
        <div className="brand-mark"><Layers3 size={19} /></div>
        <div>
          <span className="brand-name">ICON FOUNDRY</span>
          <span className="brand-version">MAC UTILITY / 0.1</span>
        </div>
        <div className="topbar__rule" />
        <span className={`status-light status-light--${conversion.status}`}>
          <span /> {conversion.status === "building" ? "FORGING" : "LOCAL ENGINE"}
        </span>
      </header>

      <section className="hero">
        <p className="hero__index">UTILITY № 01</p>
        <h1>One image.<br /><em>Every Mac size.</em></h1>
        <p className="hero__lede">
          Drop artwork in. Get a precise, padded <code>.icns</code> bundle out—without opening Xcode.
        </p>
      </section>

      <section className="workbench">
        <div className="workbench__input">
          <div className="panel-heading">
            <span>01 / SOURCE</span>
            <span>CENTER CROP</span>
          </div>
          <DropZone
            sourcePath={conversion.sourcePath}
            isDragging={conversion.isDragging}
            onBrowse={conversion.chooseSource}
          />
        </div>

        <div className="workbench__settings">
          <div className="panel-heading">
            <span>02 / OUTPUT</span>
            <span>MACOS ICNS</span>
          </div>
          <div className="settings-card">
            <OutputDirectoryField value={conversion.outputDir} onChoose={conversion.chooseOutputDir} />

            <label className="name-field">
              <span className="eyebrow">Bundle name</span>
              <span className="name-field__control">
                <input
                  value={conversion.outputName}
                  onChange={(event) => conversion.setOutputName(event.target.value)}
                  placeholder="AppIcon"
                  spellCheck={false}
                />
                <span>.icns</span>
              </span>
            </label>

            <div className="recipe">
              <span className="recipe__item"><Check size={13} /> 1024px canvas</span>
              <span className="recipe__item"><Check size={13} /> 824px safe body</span>
              <span className="recipe__item"><Check size={13} /> 10 PNG variants</span>
            </div>

            <Button
              variant="primary"
              className="forge-button"
              icon={conversion.status === "building" ? <Sparkles size={18} /> : <Hammer size={18} />}
              disabled={!conversion.canBuild}
              onClick={conversion.build}
            >
              {conversion.status === "building" ? "Forging…" : "Forge macOS icon"}
            </Button>
          </div>
        </div>
      </section>

      <footer className={`build-console build-console--${conversion.status}`}>
        <span className="build-console__icon">
          {conversion.status === "success" ? <Check size={17} /> : <FileImage size={17} />}
        </span>
        <div>
          <span className="eyebrow">Build log</span>
          <strong>{conversion.message}</strong>
          {conversion.result && (
            <small title={conversion.result.icnsPath}>{compactPath(conversion.result.icnsPath, 70)}</small>
          )}
        </div>
        {conversion.result && <ChevronRight className="build-console__arrow" size={20} />}
      </footer>
    </main>
  );
}
