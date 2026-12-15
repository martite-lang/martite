# Memories: prior art, FPGA requirements, known problems

Research gathered 2026-12-15 for the Stage 6 memory design (MARTITE.md §10.3, §13.7) and the provisional reservation of `mem` (grammar spec G1.5, K3). Nothing here is a decision. The decision taken on the day was only to **keep `mem` provisionally reserved**.

## How to read this

- Facts were collected by a research pass over primary sources (language references, specifications, vendor guides, source repositories). Quotes are verbatim unless marked.
- **[S]** marks a source that was read only through a summarising fetcher. Those quotes are short fragments and should be re-checked before being relied on.
- **[local]** marks a quote confirmed against a PDF held locally (not in this repository): UG901 v2026.1 (July 8, 2026) or UG473 v1.14 (July 3, 2019).
- "Could not verify" at the end lists everything that was looked for and not confirmed.

## 1. What this means for Martite (questions for Stage 6)

1. **Collisions versus "no X state".** MARTITE.md promises that simulation and silicon agree and that no undefined value exists in the language. Most languages surveyed leave at least one read/write collision undefined, and the hardware itself is undefined when two clocks are involved (section 3). Martite must either define every collision case (restricting itself to what the block RAM really does, or paying for bypass logic) or put the undefinable cases behind `unsafe`. This is the first thing to decide; it is larger than keyword versus type.
2. **Shape.** Three candidates: a `mem` declaration beside `sig` and `reg`; a built-in type; a built-in generic entity instantiated with `let`. The languages closest to Martite (Spade, Veryl, RustHDL/RHDL) use the entity/module shape. Spade's `Memory` type "cannot be passed around freely", the same idea as Martite's opaque `clock` and `reset`.
3. **Ports up front.** Chisel's add-a-port-anywhere memories are documented as a regret (CHIRRTL, below). Listing all ports at the point of declaration fits the one-driver, simultaneous-equations model.
4. **A few fixed shapes.** Bluespec, Clash, Spade and Silice each provide separate single-port, dual-port and ROM forms rather than one configurable memory.
5. **Initial contents mandatory.** Amaranth and Silice require them. It follows from the no-undefined-values rule, and 7-series block RAM is initialised from the bitstream.
6. **Contents cannot be reset.** A memory is power-on-only by nature, which matches the per-register reset model (`init` versus `reset`).
7. **Synchronous read is what makes a block RAM.** An asynchronous read forces LUT RAM or registers on every toolchain surveyed.

## 2. Prior art

| Language | Shape | Read model | Read-during-write | Init | Multi-clock |
|---|---|---|---|---|---|
| FIRRTL | declaration (`mem`) | `read-latency` ≥ 0 | `old` / `new` / `undefined` | out of scope of spec | per-port `clk` |
| CHIRRTL | declaration + port statements | `cmem` / `smem` | on `smem` | unverified | clock per `mport` |
| Chisel | library object | `Mem` async; `SyncReadMem`/`SRAM` sync | default undefined; optional `ruw` | external file | per-port clock |
| Amaranth | library component, builder ports | per port: `"comb"` or clocked | `transparent_for` per write port, else old | mandatory `init` | per-port domain |
| SpinalHDL | library class, port methods | `readAsync` / `readSync` | `dontCare` / `readFirst` / `writeFirst`; emitted HDL always `readFirst` | `initialContent` / `init` | `clockCrossing` |
| Clash | function | `blockRam` 1 cycle; `asyncRam` comb. | old (+`readNew`); TDP same-port new, cross-port undefined | constant `Vec`/file; none for TDP or `asyncRam` | `asyncRam`, TDP |
| Spade | std-lib entity + built-in | `dp_bram` 1 cycle; `read_memory` comb. | undefined (`dp_bram`) | `clocked_memory_init` (not examined) | separate write/read clocks |
| Veryl | std-lib module (inference style) | comb., or registered with `BUFFER_OUT` | not stated | reset value only | single clock |
| Bluespec | library module | `RegFile.sub` value method; BRAM latency 1 or 2 | unverified | hex/binary file | `mkSyncBRAM2Server` |
| Hardcaml | function | async primitive + registers | `Read_before_write` / `Write_before_read`; `Dual_port` no-change | `initialize_to` | `Dual_port` single clock; otherwise unverified |
| Silice | declaration (`bram`…) | "typically" 1 cycle | not stated | mandatory, or `uninitialized` | `dualport_bram<@c0,@c1>` |
| RustHDL / RHDL | library struct | synchronous | RHDL: not defined | iterator / map | separate read/write clocks |
| Yosys RTLIL | IR cells | per-port `CLK_ENABLE` | per port-pair transparency / X masks, else old | `INIT`, `$meminit_v2` | per-port `CLK` |
| Verilog/VHDL | none (template inference) | by coding pattern | by coding pattern | `initial` / `$readmem` / default value | by coding pattern |

### FIRRTL

Language-level declaration with all ports listed up front. Source: https://github.com/chipsalliance/firrtl-spec/blob/main/spec.md ("Memory Instances").

```
mem mymem :
  data-type => UInt<8>
  depth => 256
  reader => r
  writer => w
  read-latency => 1
  write-latency => 1
  read-under-write => undefined
```

- "A non-negative integer literal indicating the read latency for all read ports"; "A positive integer literal indicating the write latency".
- Each port carries its own `clk`, `en`, `addr`; write ports carry `mask`.
- Read-under-write: "The flag may take on three settings: `old`, `new`, and `undefined`."
- Read enable low: "the value in the `data` field, after the appropriate read latency, is undefined."
- Multi-clock collision: "the data that is read out of the read port is undefined."
- Two writers to one address: "the stored value is undefined."
- Init: "It is beyond the scope of this specification how ROMs are initialized."

### CHIRRTL

`cmem`/`smem` declarations plus separate `mport` statements. Not in the FIRRTL spec; documented in the CIRCT rationale: https://circt.llvm.org/docs/Dialects/FIRRTL/RationaleFIRRTL/

- "Chisel memories have an operation to add a memory port to a memory, while FIRRTL memories require all ports to be defined up front."
- "FIRRTL memory operations were created because it was thought that a concrete memory primitive, that looks like an instance, is a better design for a compiler IR."
- "The lowering from Chisel memories to FIRRTL memories proved far more complicated than originally envisioned, specifically surrounding the type of ports, inference of enable signals, and inference of clocks."
- "their strange behavior has lead to discussions to remove, improve, or totally redesign them."

### Chisel

Library objects `Mem`, `SyncReadMem`, `SRAM`. Sources: https://www.chisel-lang.org/docs/explanations/memories and https://github.com/chipsalliance/chisel/blob/main/core/src/main/scala/chisel3/Mem.scala

```scala
val mem = SyncReadMem(1024, UInt(32.W))
mem.write(io.addr, io.dataIn)
io.dataOut := mem.read(io.addr, io.enable)
```

- `Mem` is "combinational/asynchronous-read, sequential/synchronous-write" and "will likely be synthesized to register banks".
- `SyncReadMem`: "If the same memory address is both written and sequentially read on the same clock edge, or if a sequential read enable is cleared, then the read data is undefined."
- An optional `ruw` parameter (`ReadFirst`/`WriteFirst`/`Undefined`) was added in 2019: https://github.com/chipsalliance/chisel/pull/1183
- Masks: "Chisel will infer masks if the data type of the memory is a vector."
- Init: external hex/binary file emitted as `readmemh`/`readmemb`; "Chisel does not validate the file contents nor its location." (https://github.com/chipsalliance/chisel/blob/main/docs/src/appendix/experimental-features.md)
- `SRAM(1024, UInt(8.W), numRead, numWrite, numReadwrite)` declares port counts explicitly. Overloads take `readPortClocks`, `writePortClocks`, `readwritePortClocks` and a `memoryFile` (https://github.com/chipsalliance/chisel/blob/main/src/main/scala/chisel3/util/SRAM.scala).

### Amaranth

Library component with a builder API. Sources: https://amaranth-lang.org/rfcs/0045-lib-memory.html and https://amaranth-lang.org/docs/amaranth/latest/stdlib/memory.html

```python
memory = Memory(shape=unsigned(8), depth=16, init=[])
wr_port = memory.write_port()
rd_port = memory.read_port(transparent_for=(wr_port,))
```

- "Read ports can be synchronous … or asynchronous (where the memory row is accessed continuously); write ports are always synchronous."
- `read_port(domain="comb")` is the asynchronous read. Write ports cannot be `"comb"`, "so as to avoid creating an array of latches."
- Byte enables come from `granularity`.
- "The `init` parameter is mandatory".
- Each port has its own `domain`; a transparency set "must belong to the same memory and clock domain."
- RFC rationale for replacing the old `amaranth.hdl.Memory`: it could not be a component or have a customised lowering. "both open source and proprietary toolchain components have had bugs related to memory mapping… Vivado in particular has longstanding issues around LUTRAM read port inference." "ASIC flows often support SRAM only in the form of pre-compiled black boxes."
- Platforms can override the implementation through `platform.get_memory()`.
- The transparency redesign came from https://github.com/amaranth-lang/amaranth/issues/216 (section 4).

### SpinalHDL

Library class `Mem`, with ports made by method calls. Source: https://spinalhdl.github.io/SpinalDoc-RTD/master/SpinalHDL/Sequential%20logic/memory.html

```scala
val mem = Mem(Bits(32 bits), wordCount = 256)
mem.write(enable = io.writeValid, address = io.writeAddress, data = io.writeData)
io.readData := mem.readSync(enable = io.readValid, address = io.readAddress)
```

- "Memory ports in SpinalHDL are not inferred, but are explicitly defined."
- Other ports: `readAsync`, `readWriteSync`. Options: `mask`, `readUnderWrite` (`dontCare`/`readFirst`/`writeFirst`), `clockCrossing`.
- "The generated VHDL/Verilog is always in the `readFirst` mode, which is compatible with `dontCare` but not with `writeFirst`."
- Blackboxing exists "Because it's impossible to infer all ram kinds by using regular VHDL/Verilog".
- Init: `Mem(type, initialContent)` or `init`.
- Technology kinds: `auto`, `ramBlock`, `distributedLut`, `registerFile`.

### Clash

Functions. Sources: https://github.com/clash-lang/clash-compiler/blob/master/clash-prelude/src/Clash/Explicit/BlockRam.hs and `.../Explicit/RAM.hs`

```haskell
bram40 clk en = blockRam clk en (replicate d40 1)   -- rdAddr -> Maybe (wrAddr, value) -> out
```

- `blockRam`: "Read value is delayed by 1 cycle"; "Initial output value is /undefined/".
- Initial content is a `Vec` that "MUST be a constant".
- Read-before-write by default: "Use the adapter 'readNew' for obtaining write-before-read semantics".
- `asyncRam` is in a module described as "RAM primitives with a combinational read port" and takes separate write and read clocks. "Initial content of the RAM is /undefined/".
- `trueDualPortBlockRam clkA clkB opA opB`: "the same-port read/write behavior is: WriteFirst. For mixed-port read/write, when port A writes to the address port B reads from, the output of port B is undefined".

### Spade

Standard-library entity over a compiler built-in. Source: https://docs.spade-lang.org/memories.html

```
let (w, r) = inst std::mem::dp_bram::<8, bool, 255>(clk, clk);
w.write(5, Some(true));
let read_out = r.inst(1) read(clk, 5);
```

- Rationale: "memories are also very different from a large bank of registers… For this reason, Spade has a dedicated mechanism for dealing with memories."
- `dp_bram` takes a write clock and a read clock. "If writes and reads happen to the same address in the same clock cycle, the behaviour is undefined."
- Low level: `clocked_memory(clk, writes: [(bool, addr, D); WritePorts]) -> Memory<D, N>` plus `read_memory`. "reads from this memory primitive are combinational by default, but can be made clocked by adding registers on the output."
- `Memory` "is also a special type that cannot be passed around freely."

### Veryl

A standard-library module `$std::ram`, written as an unpacked array `var` plus `always_ff`, i.e. Verilog-style inference. Source: https://github.com/veryl-lang/veryl/blob/master/crates/std/veryl/src/ram/ram.veryl

- Parameters: `WORD_SIZE`, `DATA_TYPE`, `BUFFER_OUT`, `USE_RESET`, `INITIAL_VALUE`.
- One write port and one read port on a single clock.
- The read is combinational (`q = ram_data[i_adrb]`) unless `BUFFER_OUT` is set.

### Bluespec

Library modules. Sources: https://github.com/B-Lang-org/bsc/blob/main/doc/libraries_ref_guide/LibDoc/BRAM.tex and `.../RegFile.tex`

```
BRAM_Configure cfg = defaultValue; cfg.loadFormat = tagged Hex "ram.txt";
BRAM2Port#(UInt#(15), Bit#(16)) bram <- mkBRAM2Server(cfg);
```

- `latency`: "1 indicates that the address on the read is registered, 2 indicates that both the address on the read input and the data on the read output are registered."
- Requests are structs with `write`, `address`, `datain`; byte-enable variants `BRAMRequestBE`.
- `mkSyncBRAM2Server` is "2 port, dual clock".
- `RegFile`: "5-read-port 1-write-port register array modules" with methods `upd` and `sub`. `RegFileLoad` variants take a hex file.

### Hardcaml

Functions. Sources: https://github.com/janestreet/hardcaml/blob/master/kernel/signal_intf.ml and `src/ram.mli`

```ocaml
(multiport_memory 256
   ~write_ports:[| { write_clock = clock; write_enable; write_address = address; write_data } |]
   ~read_addresses:[| address |]).(0) |> reg spec
```

- `multiport_memory`: "Synchronous write / asynchronous read memory… Placement of registers on the address or data output will allow synthesizers to infer RAMs".
- `Ram.create ~collision_mode` takes `Read_before_write | Write_before_read`.
- `Ram.Dual_port`: "implements [No_change] address collision mode, as this is the only commonly supported mode across xilinx ram types (especially UltraRAM)."
- Init via `?initialize_to`.

### Silice

Language-level declarations. Source: https://github.com/sylefeb/Silice/blob/master/learn-silice/Documentation.md

```c
bram int8 table[4] = {42,43,44,45};
table.wenable = 0; table.addr = 2;
++:
a = table.rdata;
```

- Keywords `bram`, `brom`, `dualport_bram`; members `addr`, `wenable`, `rdata`, `wdata`.
- "accessing a block RAM typically requires a one-cycle latency."
- "Block RAMs are only initialized when the FPGA is configured."
- Initialiser is mandatory, or `uninitialized`.
- Two clocks: `dualport_bram int8 table<@clock0,@clock1>[4] = {...};`

### RustHDL and RHDL

- RustHDL: library struct `RAM<D, N>` with signals `read_address`, `read_clock`, `read_data`, `write_address`, `write_clock`, `write_data`, `write_enable`. Emits a fixed Verilog template with a synchronous read and an `initial` block. Source: https://github.com/samitbasu/rust-hdl/blob/main/rust-hdl-widgets/src/ramrom/ram.rs
- RHDL: library structs `SyncBRAM<T, N>` and `AsyncBRAM`. "Reading and writing to the same address cell at the same clock cycle does not result in defined behavior." "This block ram is not 'combinatorial' but is rather 'fully registered'"; combinational-read RAMs "are generally not portable." `AsyncBRAM` "supports two different clocks". Initial contents are passed to `new(initial)`. Source: https://github.com/samitbasu/rhdl/tree/main/crates/rhdl-fpga/src/core/ram

### Yosys RTLIL

IR cells. Source: https://yosyshq.readthedocs.io/projects/yosys/en/latest/cell/word_mem.html

- `$memrd_v2`: `CLK_ENABLE` ("Otherwise this read port is asynchronous"), `CLK_POLARITY`, `TRANSPARENCY_MASK`, `COLLISION_X_MASK`, `ARST_VALUE`, `SRST_VALUE`, `INIT_VALUE`, `CE_OVER_SRST`, plus wide ports.
- "Transparency can only be enabled between synchronous ports sharing a clock domain… Otherwise the old value is returned."
- `$memwr_v2`: per-bit `EN`, `PORTID`, `PRIORITY_MASK`.
- `$mem_v2`: `SIZE`, `ABITS`, `WIDTH`, `INIT`, `RD_PORTS`, `WR_PORTS`.

### Verilog / VHDL baseline

No memory construct: an array plus clocked processes, matched by tool templates. Example from UG901 (`simple_dual_one_clock.v`):

```verilog
reg [15:0] ram [1023:0];
always @(posedge clk) if (ena) if (wea) ram[addra] <= dia;
always @(posedge clk) if (enb) dob <= ram[addrb];
```

Init is by `initial`/`$readmemh` in Verilog, or a signal default value or file function in VHDL.

## 3. What FPGA tools need

### Vivado (UG901)

The research pass read v2022.2 (https://www.xilinx.com/support/documents/sw_manuals/xilinx2022_2/ug901-vivado-synthesis.pdf); items marked [local] were confirmed in v2026.1.

- [local] Table 5, "Distributed RAM versus Dedicated Block RAM": both write synchronously; distributed RAM reads asynchronously, dedicated block RAM reads synchronously.
- [local] "Tool can choose between distributed RAM and dedicated block RAM based on the RAM characteristics described in the HDL source code. Also, weigh the availability of block RAM resources and whether you enforced an implementation style with the RAM_STYLE attribute."
- `RAM_STYLE` values: `block`, `distributed`, `registers`, `ultra`, `mixed`, `auto`.
- Capabilities: single-port, simple dual port, true dual port; up to two write ports; multiple read ports; write enable; RAM enable; data output reset; [local] "Optional output register (block RAM)"; [local] "Byte write enable (block RAM)"; [local] "Each RAM port can be controlled by its distinct clock, port enable, write enable, and data output reset."; [local] "Initial contents specification".
- [local] "Read-first: Old content is read before new content is loaded". "Write-first: New content is immediately made available for reading. Write-first is also known as read-through." "No-change: Data output does not change as new content is loaded into RAM." "You can describe a different synchronization mode for each port of the RAM."
- [local] Byte enables: "Allowed write column widths: 8-bit, 9-bit, 16-bit, 18-bit (multiple of 8-bit or 9-bit)". For other widths "Vivado synthesis uses separate RAMs for each column".
- [local] "CAUTION! Ensure to never read and write to the same address during the same clock cycle on a true dual-port memory. If that happens, the RTL and post-synthesis simulations can be different."
- From v2022.2 only, not found under this wording in v2026.1: for a simple dual-port RAM with a registered read address, Vivado sets WRITE_FIRST and "if a design writes to the same address that it is reading from, the output of the RAM is unpredictable."
- From v2022.2 only: UltraRAM "acts like a NO_CHANGE memory"; "the clocks have to be the same for both ports"; "only resets of 0 are supported". (v2026.1 has: "UltraRAM does not provide a settable SRVAL. Only 0 initial value of reset is supported.")

### 7-series block RAM (UG473 v1.14) [local]

Read locally after the research pass; fills two of its gaps.

- "The read-during-write outputs have one of three operating modes: WRITE_FIRST, READ_FIRST, and NO_CHANGE." WRITE_FIRST is the default.
- "An address collision is when both block RAM ports access the same address location in the same clock cycle."
- "When both ports are reading, the operations complete successfully." "When both ports are writing different data, the memory location is written with non-deterministic data." "When one port is writing and the other port is reading, the write is always successful but the resulting read memory value can vary." (Tables 1-4 and 1-5 give the cases; `X` there means "Undeterministic value".)
- "Using READ_FIRST mode has a 15% power penalty over NO_CHANGE and should only be used when necessary for functionality or address collision mitigation."
- "In SDP mode, the WRITE_FIRST mode is automatically mapped to the NO_CHANGE mode for power savings."
- "INIT_xx attributes define the initial memory contents. By default, block RAM is initialized with all zeros during the device configuration sequence."
- "The INIT (single-port) or INIT_A and INIT_B (dual-port) attributes define the output latches or output register values after configuration… the default value is 0."

### Quartus (Altera Design Recommendations 25.1) [S]

https://docs.altera.com/r/docs/683082/25.1/quartus-prime-pro-edition-user-guide/use-synchronous-memory-blocks and sibling pages `check-read-during-write-behavior`, `avoid-unsupported-reset-and-control-conditions`, `specifying-initial-memory-contents-at-power-up`, `simple-dual-port-dual-clock-synchronous-ram`

- "Memory blocks in Altera FPGA are synchronous." Synthesis "implements asynchronous memory logic in regular logic cells."
- "if your source code specifies unsupported read-during-write behavior for the RAM blocks, the Quartus Prime software implements the logic in regular logic cells".
- Same clock: synthesis can "add extra bypass logic". "If the write and read clocks are different, synthesis cannot reliably add bypass logic".
- `ramstyle = "no_rw_check"` lets the tool choose the behaviour.
- "The RAM contents of Altera FPGA memory blocks cannot be cleared with a reset signal"; such HDL "is implemented in regular logic cells".
- "dedicated RAM block outputs always power-up to zero". Initial contents come from an `initial` block or VHDL default value, converted to a `.mif`.

### Yosys

https://yosyshq.readthedocs.io/projects/yosys/en/latest/using_yosys/synthesis/memory.html

- "If any read port is asynchronous, only LUT RAM (or FF RAM) can be used."
- Block RAM "Supports only synchronous reads"; "Usually supports true dual port (with notable exception of ice40 that only supports SDP)".
- LUT RAM is "Supported on most FPGAs (with notable exception of ice40)".
- "If there is more than one write port, only block RAM can be used, and this needs to be a hardware-supported true dual port pattern".
- "If explicit initialization is not used the initial memory value is undefined."
- Same-clock SDP: "yosys will ensure read-first behavior. This may require extra circuitry".
- Clock-domain-crossing SDP: "No behavior guarantees in case of simultaneous read and write to the same address".
- TDP with one clock: "it's likely that 'undefined collision' mode needs to be manually selected to enable TDP memory inference".
- Same-clock read-first TDP "will only work on some targets (Xilinx, Nexus)".
- Read-port resets or initial values not native to the target get "small emulation circuitry".
- iCE40 SPRAM: "Does not support initial data". UltraRAM: "Initial data must be all-0".

### Lattice iCE40 (FPGA-TN-02002-1.7)

https://www.latticesemi.com/view_document?document_id=47775

- "Each EBR is a 256-word deep by 16-bit wide, two-port register file" with separate write and read ports and clocks. Per-bit `MASK`.
- "all EBR read operations are synchronized to the rising edge of RCLK".
- "The data contents for an EBR block can be optionally pre-loaded during iCE40 configuration. If not pre-loaded… the EBR contents must be initialized by the iCE40 application before the EBR contents are valid."
- "the RDATA port is not automatically reset after configuration… the initial RDATA read value is undefined."
- Yosys library entry: `init any;`, ports `sw` and `sr` (https://github.com/YosysHQ/yosys/blob/main/techlibs/ice40/brams.txt).

### Lattice ECP5 (FPGA-TN-02204-1.6)

https://www.latticesemi.com/view_document?document_id=50466

- DP16KD is the true dual-port primitive.
- "the inputs that go into the memory are always registered… The output data of the memory is optionally registered".
- "The Reset (or RST) signal only resets input and output registers of the RAM. It does not reset the contents".
- `WRITEMODE`: NORMAL ("output data does not change"), WRITETHROUGH, and READBEFOREWRITE ("supported for x9, x18 and x36 data widths").
- "simultaneous read access from one port and write access from the other port to the same memory address is not recommended. The read data may be unknown".
- Byte enable "per 8-bits or 9-bits".
- Init: "it is possible to specify the power-on state of each bit"; "In case of static initialization, the memory values are stored in the bitstream."
- Inference: "Memory sizes smaller than 2K bits are automatically mapped to Distributed mode".

## 4. Known problems in other languages

1. **Chisel `ruw` reported ineffective** (open issue): "The generated verilog code always behaves as WriteFirst." https://github.com/chipsalliance/chisel/issues/4433
2. **Chisel/FIRRTL true dual port [S]**: "true dual port memories with two read/write ports are not supported regardless of clocking". The reporter got LUTs and flip-flops instead of DP16KD. https://github.com/chipsalliance/chisel/issues/1788
3. **CHIRRTL**: port-on-demand memories with enable and clock inference are documented as a design regret (quotes in section 2).
4. **Amaranth transparency model**: "Transparent read ports should not be the default, since it is expensive… Transparency between different clock domains is impossible with BRAMs and will result in a (silent) failure during synthesis." https://github.com/amaranth-lang/amaranth/issues/216
5. **Amaranth AsyncFIFO on iCE40**: "specifies a transparent read port and that doesn't work on iCE40 across clock domains". https://github.com/amaranth-lang/amaranth/issues/173
6. **Vivado with a transparent port** (open issue): the reporter says it "leads to non-functional gateware" unless `rw_addr_collision = "yes"` is set. https://github.com/amaranth-lang/amaranth/issues/1589
7. **Vivado's own warnings**: the UG901 caution on true dual-port collisions and the simple dual-port "unpredictable" note (section 3).
8. **SpinalHDL in Quartus [S]**: "RAM logic 'ram' is uninferred due to unsupported read-during-write behavior". The maintainer's fix: "memory write ports should never be in the same process, to avoid infering a write ordering." https://github.com/SpinalHDL/SpinalHDL/issues/243
9. **SpinalHDL docs**: "there is no universal VHDL/Verilog language template to infer mixed-width ram"; "synthesis tool don't support an unified way to infer byte mask".
10. **Hardcaml**: "inference is very picky if you muck around with the address"; multibit enables and port scaling generate valid RTL "but backend tool inference is unlikely to work".
11. **Initialisation**: the Amaranth RFC 45 footnote says mandatory init "usually works on the FPGA (not in case of iCE40 SPRAM…), but only at first boot… and it does not work at all on ASIC SRAMs." Clash's `trueDualPortBlockRam` "has no API to set the initial contents" [S] (https://github.com/clash-lang/clash-compiler/issues/2199).

## 5. What a memory construct has to be able to express

- **Element type/width and depth**: every source carries both; depth need not be a power of two (FIRRTL, Hardcaml `?size`).
- **Number and kind of ports (read, write, read-write)**: FIRRTL, Chisel SRAM, Yosys. Real true dual-port blocks have combined read-write ports, and FIRRTL splitting them lost TDP inference (problem 2).
- **Clock per port**: needed for two-clock SDP and TDP (FIRRTL `clk`, Amaranth `domain`, UG901 "distinct clock").
- **Read kind per port, asynchronous or synchronous**: "If any read port is asynchronous, only LUT RAM (or FF RAM) can be used" (Yosys); block RAM is synchronous-read only (UG901, Altera, iCE40).
- **Read latency or optional output register**: FIRRTL `read-latency`, Bluespec `latency` 1 or 2, ECP5 and UG901 optional output register.
- **Read enable, and the output value when not enabled**: FIRRTL and Chisel say undefined; Chisel says values are "not guaranteed to be held". A clock enable on the read address can break inference (Altera).
- **Write enable**: universal.
- **Write mask and its granularity**: FIRRTL `mask`, Amaranth `granularity`, Yosys per-bit `EN`. Native units differ: iCE40 per bit, ECP5 and Xilinx 8 or 9 bits.
- **Same-port read-during-write**: read-first, write-first, or no-change (UG901; UG473; ECP5 `WRITEMODE`).
- **Cross-port read-during-write, per read/write port pair**: old, new, or undefined (Yosys masks; Amaranth `transparent_for`). Only meaningful within one clock domain.
- **Explicit "undefined on collision" option**: needed for two-clock memories (FIRRTL, Altera, ECP5, Yosys, UG473) and to allow TDP inference (Yosys).
- **Write-write collision**: undefined, or a priority order (FIRRTL; Yosys `PRIORITY_MASK`; UG473 "non-deterministic data").
- **Initial contents**: none, a constant, or a file. Required for ROM. Not available on iCE40 SPRAM; UltraRAM must be all-zero. Contents hold only from configuration, not after reset.
- **ROM, i.e. no write ports**: FIRRTL constant memory type; Silice `brom`; Yosys never uses LUT RAM for ROMs.
- **No reset of contents**: Altera and ECP5 state that contents cannot be reset; a described content reset forces logic cells.
- **Reset and initial value of the read data register**: Yosys `ARST`/`SRST`/`INIT_VALUE`, UG901 data output reset, UG473 `INIT_A`/`INIT_B`, ECP5 RST. iCE40 RDATA is undefined after configuration.
- **Implementation hint (block, distributed, registers)**: `RAM_STYLE`/`ramstyle`, SpinalHDL `setTechnology`.
- **Escape to a vendor primitive or black box**: SpinalHDL blackboxing, Amaranth `get_memory`, the Amaranth RFC's ASIC rationale.
- **Asymmetric port widths (optional)**: Yosys wide ports, SpinalHDL mixed-width; not portably inferable.

## Could not verify

- Altera/Quartus pages on intel.com and the Intel PDF CDN refused access (HTTP 403). The docs.altera.com quotes come only through the summarising fetcher.
- Quartus per-family read-during-write modes (M20K versus MLAB), byte-enable inference and true-dual-port inference rules were not retrieved.
- The two UG901 quotes marked "v2022.2 only" were not found under that wording in v2026.1 and were not chased further.
- iCE40 EBR read-during-write behaviour is not stated in FPGA-TN-02002.
- Whether ECP5 distributed RAM is asynchronous-read was not found in FPGA-TN-02204.
- CHIRRTL has no formal specification. The mapping of `cmem` to read-latency 0 and `smem` to read-latency 1 is from a community answer only.
- Chisel issue 4433 is an open user report, not a maintainer-confirmed defect.
- Whether Veryl has any memory construct beyond arrays and `$std::ram`: only the standard-library source was checked.
- Silice and Bluespec BRAM read-during-write behaviour; whether `RegFile.sub` is documented with the word "combinational".
- Hardcaml `Read_port` fields and per-port clocks for `Ram.create`.
- Spade `clocked_memory_init` details.
- The Yosys PR and rationale for the `$mem_v2` redesign were not found. The Amaranth RFC only refers to "lessons learned from the Yosys memory cell redesign".
- RustHDL read-during-write semantics beyond the emitted template.
