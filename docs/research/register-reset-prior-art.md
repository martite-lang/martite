# Register start values and reset: prior art, toolchain facts, known problems

Research gathered 2026-12-15 to settle the conflict between MARTITE.md (reset per entity) and the grammar spec (reset opt-in per register, B1). The decision taken on the day is recorded in MARTITE.md §13.2 and the grammar spec's decision log: **per register, two words (`init` / `reset`), one value for both roles**.

## How to read this

- Facts were collected by a research pass over primary sources. Quotes are verbatim but often fragments, because the fetch tool capped quotes at about 125 characters.
- **(S)** marks a fact seen only in a search-result excerpt, where the page itself could not be fetched.
- **[local]** marks a quote confirmed against a PDF held locally (not in this repository): UG901 v2026.1, UG949 v2026.2, UG474 v1.9, or WP272 v1.0.1.
- "Could not verify" at the end lists everything that was looked for and not confirmed.

## 1. What this means for Martite

1. **Vendor advice is per register.** WP272 ends on "Does this bit need to be reset"? and UG949 says "Do not code the reset by default without ascertaining its real need." A per-entity rule is too coarse to follow either.
2. **Style per domain, participation per register is the mainstream split.** Amaranth, SpinalHDL, Clash and Veryl choose synchronous/asynchronous and polarity per domain or project; Amaranth and SpinalHDL leave participation to each register. Spade has almost exactly Martite's two forms: `initial(v)` and `reset(rst: v)`.
3. **One value for power-on and reset avoids a known trap.** Tools disagree about which wins when the two differ (section 5, item 2), and ECP5 and Gowin require them equal on a register that has a reset (section 2).
4. **The power-on promise holds on 7-series and is not universal.** Xilinx, Altera and iCE40 (via Yosys) honour or emulate an initial value. Microchip flash FPGAs power up "in an unknown state", and ASIC flows reportedly ignore initial values. A backend for such a target cannot honour an `init`-form register.
5. **Start-up release is a hazard for `init`-only state.** WP272: when a reset is released asynchronously to the clock "there is no way to guarantee that all flip-flops will be released on the same clock edge", and "The release of the Global Set/Reset (GSR) within the device is also a global reset". Recorded as an open question in MARTITE.md §13.

## 2. Is a Verilog initial value honoured in hardware?

| Target | Honoured? | Restrictions | Source |
|---|---|---|---|
| Vivado (7-series, UltraScale) | Yes | Initial value must be a constant, cover all bits, and not be a function call. [local] "When you assign a register as an initial value in a declaration, Vivado synthesis sets this value on the output of the register at global reset or power up." [local] "The value is independent of any local reset." Applied by the global set/reset (GSR) net at end of configuration. | UG901 https://docs.amd.com/r/2023.1-English/ug901-vivado-synthesis/Initial-Values ; UG949 https://docs.amd.com/r/en-US/ug949-vivado-design-methodology/When-and-Where-to-Use-a-Reset |
| 7-series flip-flop hardware | Yes | [local] UG474: "The initial state after configuration or global initial state is defined by separate INIT0 and INIT1 attributes." "7 series devices can set INIT0 and INIT1 independent of SRHIGH and SRLOW." GSR: "When High, asynchronously places all registers and flip-flops in their initial state." | UG474 v1.9 |
| Vivado: registers absorbed into DSP/BRAM | Unverified for initial values | [local] "Some resources such as the DSP48 and block RAM have only synchronous resets for the register elements within the block." | UG949 https://docs.amd.com/r/2023.1-English/ug949-vivado-design-methodology/Synchronous-Reset-vs.-Asynchronous-Reset |
| Quartus (all Altera families) | Yes, emulated | "Registers in the device core power-up to a low ( 0 ) logic level on all Altera FPGA devices." A 1 is produced by NOT gate push-back, which "adds an inverter to the input and the output of the register". If the device lacks two async controls, "you cannot set a different power-up state and reset state." Default: "Analysis & Synthesis derives power-up conditions for your design by elaborating these constructs" (an option turns this off). | https://docs.altera.com/r/docs/683082/25.1.1/quartus-prime-pro-edition-user-guide-design-recommendations/register-power-up-values ; .../specifying-a-power-up-value ; https://resources.altera.com/quartushelp/22.2/logicops/logicops/def_ignore_verilog_initial_constructs.htm |
| Yosys, iCE40 | Yes, emulated | Silicon powers up to 0 only: "For PLB flip-flops, the wake-up state is always reset". `synth_ice40` runs `dfflegalize` with every cell type declared init-0-only; the pass legalises by "adding inverters on the D and Q pins and inverting the init/reset values". The older `ice40_ffinit` (v0.9) said: "Add inverters to implement nonzero init values." In 2015 init values were ignored entirely (issue #80). | https://www.latticesemi.com/en/Support/AnswerDatabase/3/8/7/3878 ; https://raw.githubusercontent.com/YosysHQ/yosys/main/techlibs/ice40/synth_ice40.cc ; https://raw.githubusercontent.com/YosysHQ/yosys/main/passes/techmap/dfflegalize.cc ; https://github.com/YosysHQ/yosys/issues/80 |
| Yosys, ECP5 | Yes in the netlist | A plain flip-flop accepts init 0 or 1, mapped to `TRELLIS_FF` with `REGSET("SET")` or `("RESET")` and `GSR("AUTO")`. A flip-flop with sync or async reset is declared `r`: "init value has to match reset value"; otherwise `dfflegalize` rewrites it or errors with "unsupported initial value and async reset value combination". | https://raw.githubusercontent.com/YosysHQ/yosys/main/techlibs/lattice/synth_lattice.cc ; .../techlibs/lattice/cells_map_trellis.v |
| Lattice Diamond / Radiant | Not confirmed from vendor docs | Radiant 2026.1 notes: "Synplify Pro introduces enhanced checking for register initialization on flops with asynchronous set/reset." Users report the Lattice Synthesis Engine ignoring initialisers on MachXO2/XO3 (forum and blog, (S)). | https://www.latticesemi.com/Products/DesignSoftwareAndIP/FPGAandLDS/Radiant/RadiantVersionHistory |
| Gowin | Conflicting sources | Vendor UG288 v1.09E lists `INIT` as `1'b0,1'b1` on every flip-flop primitive (defaults: DFF/DFFR 0, DFFS/DFFP 1). Yosys says: "All DFF* have INIT, but the hardware is always initialised to the reset value regardless. The parameter is ignored." `synth_gowin` allows init 0 only on plain flip-flops and `r` on reset flip-flops. | UG288 (mirror) https://www.electronicayciencia.com/assets/2021/07/tang_nano_fpga//UG288-1.09E_Gowin%20Configurable%20Function%20Unit%20(CFU)%20User%20Guide.pdf ; https://raw.githubusercontent.com/YosysHQ/yosys/main/techlibs/gowin/cells_map.v |
| Microchip PolarFire | No | "The fabric flip-flops power up in an unknown state." "A reset pulse is required to force the initial state of flip-flops to a known value." | https://onlinedocs.microchip.com/oxy/GUID-6B69C1E4-1100-489D-9E27-D277F569B7B8-en-US-15/GUID-AB114FD6-E77B-4D25-AD1A-BA2671C8F7D0.html |
| Microchip IGLOO2 / SmartFusion2 | No (distributor source only) | "The initial value of FF (flip-flop) in FPGA Fabric is "undefined"." | Macnica FAQ https://www.macnica.co.jp/en/business/semiconductor/support/faqs/microchip/136751/ |
| ASIC (Design Compiler, Genus) | Unverified from vendor docs | Indirect only: a 2001 thread of the Verilog synthesis standard group shows a Synplify log "Ignoring initial statement", and its chair wrote "There is no plan, at least for now, to support" register initialisation. Veryl's docs say initial assignment is something "which ASIC synthesizers ignore". | https://www.accellera.org/images/eda/vlog-synth/0261.html ; https://doc.veryl-lang.org/book/print.html |

## 3. Vendor guidance on resets

### AMD/Xilinx WP272 (v1.0.1, 2008)

https://docs.amd.com/v/u/en-US/wp272 — all quotes below [local].

- "applying a global reset to your FPGA designs is not a very good idea and should be avoided."
- "When a Xilinx FPGA is configured or reconfigured, every cell is initialized".
- "Configuration has the same effect as a global reset, but it also initializes all RAM cells."
- "Circuits without feedback really do not need a reset at all."
- On shift-register LUTs (SRL16E): "These virtual flip-flops do not support reset, and this prevents synthesis tools from delivering the full advantage offered by this feature when the HDL specifies a reset." "Up to 16 times increase in size and product costs."
- "If the reset is released asynchronously to the clock (often the case), there is no way to guarantee that all flip-flops will be released on the same clock edge".
- For a one-hot state machine: "the hot state will be lost and the state machine will become cold forever."
- "The release of the Global Set/Reset (GSR) within the device is also a global reset, and just because it is part of the silicon device, it is not infallible… While the start-up sequence can be synchronized to a "user clock," it cannot be synchronized to all clocks in one design."
- It recommends a local, synchronously released reset only for the logic that needs one. Its closing question: "Does this bit need to be reset"?

### AMD UG949

All quotes below [local] in v2026.2. Web sources: https://docs.amd.com/r/en-US/ug949-vivado-design-methodology/When-and-Where-to-Use-a-Reset ; .../Resets ; .../Initialization-of-All-Inferred-Registers-SRLs-and-Memories ; https://docs.amd.com/r/2023.1-English/ug949-vivado-design-methodology/Synchronous-Reset-vs.-Asynchronous-Reset

- "Every register will be at a known state at the end of configuration. Therefore, it is not necessary to code a global reset for the sole purpose of initializing a device on power up."
- "Do not code the reset by default without ascertaining its real need."
- "resets are generally less necessary on the data path logic."
- "If a reset is needed, AMD recommends using synchronous resets."
- "Asynchronous resets have a greater probability of corrupting memory contents of block RAMs, LUTRAMs, and SRLs during reset assertion."
- "AMD highly recommends that you initialize all synchronous elements accordingly. Initialization of registers is completely inferable by all major device synthesis tools."
- Not re-checked locally: an asynchronous reset on a multiplier "might result in registers placed in the slices rather than the DSP block"; "A misplaced reset on an array can mean the difference between inferring one block RAM" and many registers.

### Altera/Intel

- Design Recommendations, section 2.5.1: "Optionally you can force all registers into their appropriate values after reset through an explicit reset signal."
- The Power-Up Level attribute "forces synthesis to perform NOT gate push-back, because synthesis tools cannot change the power-up states of core registers."
- Hyperflex handbook: "initial power-up conditions can limit the Compiler's ability to retime registers into Hyper-Registers." "Hyper-Registers lack a reset or enable signal." Its preferred approach: "use a single reset signal to place the design in a known, functional state."
- Source: https://docs.altera.com/r/docs/683353/25.1.1/hyperflex-architecture-high-performance-design-handbook/initial-conditions-and-hyper-registers

## 4. Prior art in other HDLs

| HDL | Register syntax | Reset default or opt-in | Power-on value separate from reset value? | Sync/async and polarity chosen where | Rationale or change |
|---|---|---|---|---|---|
| Chisel | `Reg(T)`, `RegInit(v)`, `RegNext(d)` | Opt-in per register. `Reg`: "no initialization value (reset is ignored)". | No language construct. The legacy Scala FIRRTL compiler had `PresetRegAnnotation`, "to initialize a register at the beginning of simulation or through the FPGA bit-stream to its `init` value." It is absent from the current CIRCT annotation list. | By reset type. `Bool` gives "synchronous reset flops"; `AsyncReset` gives asynchronous. Set per module with `RequireAsyncReset` / `RequireSyncReset`. | Maintainer, 2018: "most development of Chisel and FIRRTL has targeted toward ASICs". |
| Amaranth | `Signal(init=v)` assigned in `m.d.sync` | Default resettable; opt out with `reset_less=True`. | One value for both. "Signals assigned in a synchronous domain assume their initial value after power-on reset"; "Resettable signals assume their initial value on explicit reset". | Per clock domain. "Clock domains use synchronous reset unless otherwise specified." `async_reset` and `reset_less` are domain parameters. | RFC 43 (2024-02-12) renamed `reset=` to `init=`, calling the old name "a point of confusion". Drawback listed: "Churn." |
| SpinalHDL | `Reg(T)`, `RegInit(v)`, `Reg(T) init(v)`, `RegNext` | Opt-in per register through `init`. | One value. Reset kind `BOOT` is "supported by some FPGAs (where FF values are loaded by the bitstream)". `randBoot()` gives a random simulation value. | Per clock domain config: `resetKind` ASYNC, SYNC or BOOT, plus `resetActiveLevel`. Default is ASYNC, active high. | None found. |
| Clash | `register init d` | Reset is part of every domain. | The primitive `register#` is "A register with a power up and reset value." The domain's `InitBehavior` is `Defined` or `Unknown`. | Per domain: reset kind, init behaviour, polarity. `System` is async, defined, active high; `XilinxSystem` is sync. | Source note: "Power up values are not supported on all platforms". See section 5. |
| Spade | `reg(clk) x reset(rst: v) = e;` or `reg(clk) x initial(v) = e;` | Opt-in per register. | Separate clauses. `initial` is for "hardware which supports it (in general FPGAs and not ASICs)". | Reset is synchronous: "synchronously set to the reset value". No polarity option found. | `initial` added in 0.4.0 (2023-08-24) so a reset signal could be generated without a Verilog wrapper. |
| Veryl | `always_ff (clk, rst) { if_reset { x = 0; } else { … } }` | Opt-in per block; `always_ff` has an "optional reset variable". | Separate. An `initial` block under `#[allow(initial_assign)]` "relies on the target device initializing the variable at configuration time, which ASIC synthesizers ignore." | Project-wide `reset_type` in `Veryl.toml` (`async_low`, `async_high`, `sync_low`, `sync_high`), or per signal with types such as `reset_async_high`. | `if_reset` exists to "conceal reset polarity and synchronicity". |
| Bluespec | `mkReg(v)`, `mkRegU`, `mkRegA(v)` | Per register, by constructor. | No. `mkRegU`: "Make a register without any reset; initial simulation value is alternating 01 bits." | Per register: `mkReg` "Reset logic is synchronous"; `mkRegA` "Reset logic is asynchronous." | None found. |
| Hardcaml | `Reg_spec.create ~clock ?clear ?reset ()` then `reg spec ?enable d` | Both optional. | Not in the v0.17.1 docs. | Per spec: "This encodes the clock, synchronous clear, and asychronous reset used." Overrides: `reset_edge`, `reset_to`, `clear_level`, `clear_to`. | None found. |
| RustHDL | `DFF<T>` with `d`, `q`, `clock` | No reset port (widgets 0.46.0). | Power-on only. Emits `initial begin q = <T::default()>; end`. | Not applicable. | v0.19.1 had a reset port and `new_with_reset_val` (S); later versions dropped it. |
| RHDL | Not verified | A `ClockReset` signal is "fanned out to all of the child elements of the circuit". | Not verified. | Reset "asserted at the positive clock edge". | Described as a rewrite of RustHDL. |
| SystemVerilog / VHDL | `always_ff @(posedge clk …)`; declaration initialiser or `initial` | Opt-in, hand-coded per block. | Yes, and they can differ, but tools treat it differently (section 2). | Per always block or process. | The 1364.1 synthesis-standard group debated ignoring `initial`; Cummings, 2002: "Ignoring initial blocks is truly a very bad idea." |

Sources for the table:

- Chisel: https://www.chisel-lang.org/docs/explanations/reset ; https://www.chisel-lang.org/api/latest/chisel3/Reg$.html ; https://github.com/chipsalliance/firrtl/blob/1.5.x/src/main/scala/firrtl/annotations/PresetAnnotations.scala ; https://circt.llvm.org/docs/Dialects/FIRRTL/FIRRTLAnnotations/ ; https://groups.google.com/g/chisel-users/c/T_2jYc97Nos
- Amaranth: https://amaranth-lang.org/docs/amaranth/latest/guide.html ; https://amaranth-lang.org/rfcs/0043-rename-reset-to-init.html ; https://raw.githubusercontent.com/amaranth-lang/amaranth/main/amaranth/hdl/_cd.py
- SpinalHDL: https://spinalhdl.github.io/SpinalDoc-RTD/master/SpinalHDL/Structuring/clock_domain.html ; https://spinalhdl.github.io/SpinalDoc-RTD/master/SpinalHDL/Sequential%20logic/registers.html
- Clash: https://raw.githubusercontent.com/clash-lang/clash-compiler/master/clash-prelude/src/Clash/Signal/Internal.hs
- Spade: https://docs.spade-lang.org/registers.html ; https://docs.spade-lang.org/reference/statements.html ; https://blog.spade-lang.org/v0-4-0/
- Veryl: https://doc.veryl-lang.org/book/05_language_reference/06_declaration/03_register.html ; https://doc.veryl-lang.org/book/print.html
- Bluespec: https://csg.csail.mit.edu/6.175/resources/reference-guide.pdf (2013 revision, p. 189)
- Hardcaml: https://ocaml.org/p/hardcaml/latest/doc/Hardcaml/Reg_spec/index.html ; https://ocaml.org/p/hardcaml/latest/doc/Hardcaml/Signal/index.html
- RustHDL: https://docs.rs/rust-hdl-widgets/0.46.0/src/rust_hdl_widgets/dff.rs.html
- RHDL: https://raw.githubusercontent.com/samitbasu/rhdl/main/doc/book/src/synchronous/summary.md
- Baseline: https://www.accellera.org/images/eda/vlog-synth/0448.html

## 5. Documented problems

1. **Init lost during optimisation (Yosys issue #80, 2015).** State-machine recoding dropped the init value: "After FSM recoding the init value for the state register is gone." The one-hot machine could not leave idle on iCE40. The maintainer also said then: "the ice40 architecture does not support initialization values for the registers, so whatever initialization value you set is being ignored." Later versions emulate init 1 with inverters.
2. **Vendors disagree when power-up and reset values differ.** Clash's source says of Xilinx: "the Xilinx tooling __will ignore the reset value__ and use the power up value", citing "Source: MIA" (their marker for a missing source). Of Intel it says: "the Intel tooling __will ignore the power up value__ and use the reset value". The Xilinx half conflicts with UG901's "independent of any local reset". Altera confirms its half only for devices lacking two async controls.
3. **Init must equal async reset value on some architectures.** Yosys encodes this for ECP5 and Gowin as init type `r`. A Yosys commit says ECP5 has only an async reset pin that "resets the FF to the initial value" (S). Radiant 2026.1 made conflicting init values on async-reset flip-flops a Synplify error.
4. **Simulation matches, hardware does not.** On Microchip flash FPGAs the fabric flip-flops "power up in an unknown state", so an initialiser that simulates correctly gives no hardware guarantee. Gowin's vendor document and Yosys disagree about whether `INIT` does anything.
5. **Tool silently ignores the initialiser.** Reported for Lattice's synthesis engine on MachXO2/XO3 (blog comment, forum (S)), and for Quartus 14.0, which reportedly inferred a state machine and powered it up to 0 (S; forum page returned 403).
6. **Resets block efficient primitives.** WP272: a reset "prevents" SRL16E use, with "Up to 16 times increase in size". UG949 gives matching cases for block RAM and DSP inference (section 3).
7. **Initial values block retiming.** On Intel Hyperflex devices initial conditions limit retiming, and Hyper-Registers have no reset. If the clock is not gated at start-up the result "can result in potential overwrite of initial conditions."
8. **Asynchronous reset release.** WP272, quoted in section 3: flip-flops are not guaranteed to be released on the same clock edge, and the same applies to GSR release when a design has several clocks.
9. **Simulation unknowns.** Spade: a register with no initial value "will be undefined in simulation". SpinalHDL offers `randBoot()` "to avoid x-propagation". A DVCon paper lists uninitialised registers as a common source of unknowns (S).

## Could not verify

- Design Compiler and Genus handling of `initial` and declaration initialisers: no Synopsys or Cadence primary document was reachable.
- Final IEEE 1364.1-2002 wording on `initial`; only mailing-list discussion of a draft was found.
- Synplify Pro for Microchip handling of register initial values (reference manual returned 403).
- IGLOO2/SmartFusion2 power-up state from a Microchip document (distributor FAQ only).
- Lattice Diamond/Radiant documentation on whether its synthesis engines honour register initial values.
- ECP5 silicon behaviour from a Lattice document, and whether nextpnr actually writes `REGSET` as the power-up state; only the Yosys mapping was read.
- Initial values of Vivado registers absorbed into DSP48 or block RAM primitives.
- Intel's sync-versus-async recommendation text ("Avoid Asynchronous Register Control Signals"), AN 919's reported advice against initial power-up conditions, and the Cyclone 10 GX statement that tools "might ignore the power-up conditions". Intel.com pages redirect to a 404, and only the pages cited above were found on docs.altera.com.
- Stratix 10 "Disable Register Power-up Initialization" option (S).
- Chisel reset polarity, and whether current firtool supports preset registers.
- Amaranth 0.5 changelog wording and the `reset=` removal schedule (mirrors only).
- Whether Spade allows `reset` and `initial` together with different values.
- Veryl's default `reset_type` (the repository's sample config uses `async_low` (S)).
- Bluespec reset polarity and any FPGA power-on feature.
- Hardcaml `initialize_to`: absent from the v0.17.1 docs; the master source could not be fetched.
- RHDL flip-flop syntax and reset-value semantics; RustHDL's `DFFWithInit` and the v0.19.1 reset port (S).
- Whether Clash's public `register` passes the same value for power-up and reset.
- The X-propagation literature: Sutherland's DVCon paper is at https://dvcon-proceedings.org/wp-content/uploads/im-still-in-love-with-my-x.pdf but was not read.
