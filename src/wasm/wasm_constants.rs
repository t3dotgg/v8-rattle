// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-constants.h

use crate::src::common::globals::kSystemPointerSize;

/// Binary encoding of the module header.
pub const kWasmMagic: u32 = 0x6d736100;

pub const kWasmVersion: u32 = 1;

/// Binary encoding of value and heap types.
/// TODO(manoskouk): The spec now defines kWaitQueueCode as 0x68 which is the
/// same as kContRefCode. Fix it when the spec adjusts.
pub type ValueTypeCode = u8;
/// Current value types
pub const kVoidCode: ValueTypeCode = 0x40;
/// -0x01
pub const kI32Code: ValueTypeCode = 0x7f;
/// -0x02
pub const kI64Code: ValueTypeCode = 0x7e;
/// -0x03
pub const kF32Code: ValueTypeCode = 0x7d;
/// -0x04
pub const kF64Code: ValueTypeCode = 0x7c;
/// -0x05
pub const kS128Code: ValueTypeCode = 0x7b;
/// -0x08, packed type
pub const kI8Code: ValueTypeCode = 0x78;
/// -0x09, packed type
pub const kI16Code: ValueTypeCode = 0x77;
/// -0x0a, packed type
pub const kF16Code: ValueTypeCode = 0x76;
/// -0x0c
pub const kNoExnCode: ValueTypeCode = 0x74;
/// -0x0d
pub const kNoFuncCode: ValueTypeCode = 0x73;
/// -0x0e
pub const kNoExternCode: ValueTypeCode = 0x72;
/// -0x0f
pub const kNoneCode: ValueTypeCode = 0x71;
/// -0x10
pub const kFuncRefCode: ValueTypeCode = 0x70;
/// -0x11
pub const kExternRefCode: ValueTypeCode = 0x6f;
/// -0x12
pub const kAnyRefCode: ValueTypeCode = 0x6e;
/// -0x13
pub const kEqRefCode: ValueTypeCode = 0x6d;
/// -0x14
pub const kI31RefCode: ValueTypeCode = 0x6c;
/// -0x15
pub const kStructRefCode: ValueTypeCode = 0x6b;
/// -0x16
pub const kArrayRefCode: ValueTypeCode = 0x6a;
/// -0x1c
pub const kRefCode: ValueTypeCode = 0x64;
/// -0x1d
/// Non-finalized proposals below.
pub const kRefNullCode: ValueTypeCode = 0x63;
/// -0x1e
pub const kExactCode: ValueTypeCode = 0x62;
/// -0x17
pub const kExnRefCode: ValueTypeCode = 0x69;
/// -0x18
pub const kContRefCode: ValueTypeCode = 0x68;
/// -0x0b
pub const kNoContCode: ValueTypeCode = 0x75;
/// -0x19
pub const kStringRefCode: ValueTypeCode = 0x67;
/// -0x1a
pub const kStringViewWtf8Code: ValueTypeCode = 0x66;
/// -0x20
pub const kStringViewWtf16Code: ValueTypeCode = 0x60;
/// -0x1f
pub const kStringViewIterCode: ValueTypeCode = 0x61;
/// The following two are tentative, waiting for spec finalization.
/// -0x24
pub const kWaitqueueRefCode: ValueTypeCode = 0x5c;
/// -0x25
pub const kNoWaitqueueCode: ValueTypeCode = 0x5b;
/// For decoding, we build an array for all heap types with these bounds:
/// Lowest assigned code.
pub const kFirstHeapTypeCode: ValueTypeCode = kNoWaitqueueCode;
/// Highest assigned code.
pub const kLastHeapTypeCode: ValueTypeCode = kNoContCode;

/// Binary encoding of type definitions.
pub const kSharedFlagCode: u8 = 0x65;

pub const kWasmFunctionTypeCode: u8 = 0x60;

pub const kWasmStructTypeCode: u8 = 0x5f;

pub const kWasmArrayTypeCode: u8 = 0x5e;

pub const kWasmContTypeCode: u8 = 0x5d;

pub const kWasmSubtypeCode: u8 = 0x50;

pub const kWasmSubtypeFinalCode: u8 = 0x4f;

pub const kWasmRecursiveTypeGroupCode: u8 = 0x4e;

pub const kWasmDescriptorCode: u8 = 0x4d;

pub const kWasmDescribesCode: u8 = 0x4c;

/// Binary encoding of import/export kinds.
pub const kExternalExactBit: u8 = 1 << 5;

pub type ImportExportKindCode = u8;
pub const kExternalFunction: ImportExportKindCode = 0;
pub const kExternalTable: ImportExportKindCode = 1;
pub const kExternalMemory: ImportExportKindCode = 2;
pub const kExternalGlobal: ImportExportKindCode = 3;
pub const kExternalTag: ImportExportKindCode = 4;
pub const kExternalExactFunction: ImportExportKindCode = kExternalFunction | kExternalExactBit;

pub type CompactImportCode = u8;
pub const kCompactImportByModule: CompactImportCode = 0x7F;
pub const kCompactImportByModuleAndType: CompactImportCode = 0x7E;

/// The limits structure: valid for both memory and table limits.
pub type LimitsFlags = u8;
pub const kNoMaximum: LimitsFlags = 0;
pub const kWithMaximum: LimitsFlags = 1;
pub const kSharedNoMaximum: LimitsFlags = 2;
pub const kSharedWithMaximum: LimitsFlags = 3;
pub const kMemory64NoMaximum: LimitsFlags = 4;
pub const kMemory64WithMaximum: LimitsFlags = 5;
pub const kMemory64SharedNoMaximum: LimitsFlags = 6;
pub const kMemory64SharedWithMaximum: LimitsFlags = 7;

/// Flags for data and element segments.
pub type SegmentFlags = u8;
/// Active segment with a memory/table index of zero.
pub const kActiveNoIndex: SegmentFlags = 0;
/// Passive segment.
pub const kPassive: SegmentFlags = 1;
/// Active segment with a given memory/table index.
pub const kActiveWithIndex: SegmentFlags = 2;

/// Binary encoding of sections identifiers.
pub type SectionCode = i8;
/// code for unknown sections
pub const kUnknownSectionCode: SectionCode = 0;
/// Function signature declarations
pub const kTypeSectionCode: SectionCode = 1;
/// Import declarations
pub const kImportSectionCode: SectionCode = 2;
/// Function declarations
pub const kFunctionSectionCode: SectionCode = 3;
/// Indirect function table and others
pub const kTableSectionCode: SectionCode = 4;
/// Memory attributes
pub const kMemorySectionCode: SectionCode = 5;
/// Global declarations
pub const kGlobalSectionCode: SectionCode = 6;
/// Exports
pub const kExportSectionCode: SectionCode = 7;
/// Start function declaration
pub const kStartSectionCode: SectionCode = 8;
/// Elements section
pub const kElementSectionCode: SectionCode = 9;
/// Function code
pub const kCodeSectionCode: SectionCode = 10;
/// Data segments
pub const kDataSectionCode: SectionCode = 11;
/// Number of data segments
pub const kDataCountSectionCode: SectionCode = 12;
/// Tag section
pub const kTagSectionCode: SectionCode = 13;
/// Stringref literal section
pub const kStringRefSectionCode: SectionCode = 14;
/// The following sections are custom sections, and are identified using a
/// string rather than an integer. Their enumeration values are not guaranteed
/// to be consistent.
/// Name section (encoded as a string)
pub const kNameSectionCode: SectionCode = 15;
/// Source Map URL section
pub const kSourceMappingURLSectionCode: SectionCode = 16;
/// DWARF section .debug_info
pub const kDebugInfoSectionCode: SectionCode = 17;
/// Section encoding the external symbol path
pub const kExternalDebugInfoSectionCode: SectionCode = 18;
/// Unique build id to match the symbol file
pub const kBuildIdSectionCode: SectionCode = 19;
/// Instruction trace section
pub const kInstTraceSectionCode: SectionCode = 20;
/// Branch hints section
pub const kBranchHintsSectionCode: SectionCode = 21;
/// Compilation priority section
pub const kCompilationPrioritySectionCode: SectionCode = 22;
/// Instruction frequencies section
pub const kInstFrequenciesSectionCode: SectionCode = 23;
/// Call targets section
pub const kCallTargetsSectionCode: SectionCode = 24;
/// Descriptors section
pub const kDescriptorsSectionCode: SectionCode = 25;
/// Helper values
pub const kFirstSectionInModule: SectionCode = kTypeSectionCode;
pub const kLastKnownModuleSection: SectionCode = kStringRefSectionCode;
pub const kFirstUnorderedSection: SectionCode = kDataCountSectionCode;

/// Names of custom sections.
pub static kNameString: rt::Const<[i8; 5]> = rt::Const::new(rt::chars(b"name"));

pub static kSourceMappingURLString: rt::Const<[i8; 17]> = rt::Const::new(rt::chars(b"sourceMappingURL"));

pub static kInstTraceString: rt::Const<[i8; 25]> = rt::Const::new(rt::chars(b"metadata.code.trace_inst"));

pub static kBranchHintsString: rt::Const<[i8; 26]> = rt::Const::new(rt::chars(b"metadata.code.branch_hint"));

/// TODO(miladfarca): remove once switched to using Clang.
pub static kCompilationPriorityString: rt::Const<[i8; 35]> =
    rt::Const::new(rt::chars(b"metadata.code.compilation_priority"));

pub static kInstructionFrequenciesString: rt::Const<[i8; 25]> = rt::Const::new(rt::chars(b"metadata.code.instr_freq"));

pub static kCallTargetsString: rt::Const<[i8; 27]> = rt::Const::new(rt::chars(b"metadata.code.call_targets"));

pub static kDebugInfoString: rt::Const<[i8; 12]> = rt::Const::new(rt::chars(b".debug_info"));

pub static kExternalDebugInfoString: rt::Const<[i8; 20]> = rt::Const::new(rt::chars(b"external_debug_info"));

pub static kBuildIdString: rt::Const<[i8; 9]> = rt::Const::new(rt::chars(b"build_id"));

/// Binary encoding of name section kinds.
pub type NameSectionKindCode = u8;
pub const kModuleCode: NameSectionKindCode = 0;
pub const kFunctionCode: NameSectionKindCode = 1;
pub const kLocalCode: NameSectionKindCode = 2;
/// https://github.com/WebAssembly/extended-name-section/
pub const kLabelCode: NameSectionKindCode = 3;
pub const kTypeCode: NameSectionKindCode = 4;
pub const kTableCode: NameSectionKindCode = 5;
pub const kMemoryCode: NameSectionKindCode = 6;
pub const kGlobalCode: NameSectionKindCode = 7;
pub const kElementSegmentCode: NameSectionKindCode = 8;
pub const kDataSegmentCode: NameSectionKindCode = 9;
/// https://github.com/WebAssembly/gc/issues/193
pub const kFieldCode: NameSectionKindCode = 10;
/// https://github.com/WebAssembly/exception-handling/pull/213
pub const kTagCode: NameSectionKindCode = 11;

pub type CatchKind = u8;
pub const kCatch: CatchKind = 0;
pub const kCatchRef: CatchKind = 1;
pub const kCatchAll: CatchKind = 2;
pub const kCatchAllRef: CatchKind = 3;
pub const kLastCatchKind: CatchKind = kCatchAllRef;

pub type SwitchKind = u8;
pub const kOnSuspend: SwitchKind = 0;
pub const kSwitch: SwitchKind = 1;
pub const kLastSwitchKind: SwitchKind = kSwitch;

pub type MemoryOrdering = u8;
pub const kAtomicSeqCst: MemoryOrdering = 0;
pub const kAtomicAcqRel: MemoryOrdering = 1;

pub const kWasmPageSize: usize = 0x10000;

pub const kWasmPageSizeLog2: u32 = 16;

const _: () = assert!(kWasmPageSize == 1 << kWasmPageSizeLog2, "consistency");

pub const kExceptionAttribute: u32 = 0;

pub const kAnonymousFuncIndex: i32 = -1;

/// This needs to survive round-tripping through a Smi without changing
/// its value.
pub const kInvalidCanonicalIndex: u32 = u32::MAX;

/// The number of calls to an exported Wasm function that will be handled
/// by the generic wrapper. Once the budget is exhausted, a specific wrapper
/// is to be compiled for the function's signature.
/// The abstract goal of the tiering strategy for the js-to-wasm wrappers is to
/// use the generic wrapper as much as possible (less space, no need to compile),
/// but fall back to compiling a specific wrapper for any function (signature)
/// that is used often enough for the generic wrapper's small execution penalty
/// to start adding up.
/// So, when choosing a value for the initial budget, we are interested in a
/// value that skips on tiering up functions that are called only a few times and
/// the tier-up only wastes resources, but triggers compilation of specific
/// wrappers early on for those functions that have the potential to be called
/// often enough.
pub const kGenericWrapperBudget: u32 = 1000;

/// The minimum length of supertype arrays for wasm-gc types. Having a size > 0
/// gives up some module size for faster access to the supertypes.
pub const kMinimumSupertypeArraySize: u32 = 3;

/// Maximum number of call targets tracked per call.
pub const kMaxPolymorphism: i32 = 4;

/// A struct field beyond this limit needs an explicit null check (trapping null
/// access not guaranteed to behave properly).
/// LINT.IfChange(WasmMaxFieldIndexImplicitNullCheck)
pub const kMaxStructFieldIndexForImplicitNullCheck: i32 = 4000;

// LINT.ThenChange(/test/mjsunit/wasm/large-struct.js:WasmMaxFieldIndexImplicitNullCheck)

/// Compilation-hints proposal: This optimization-priority value signifies that
/// the function is only executed once, thus we only compile it eagerly with the
/// baseline tier. Greater values are not supported.
pub const kOptimizationPriorityExecutedOnceSentinel: i32 = 127;

/// Compilation-hints proposal: This value signifies that an optimization
/// priority was not specified.
pub const kOptimizationPriorityNotSpecifiedSentinel: i32 = -1;

pub static kOptimizationPriorityNotSpecifiedSentinel_: rt::Const<i32> =
    rt::Const::new(kOptimizationPriorityNotSpecifiedSentinel);

/// Numeric limits for i31ref.
pub const kInt31MaxValue: i32 = 0x3fffffff;

pub const kInt31MinValue: i32 = -kInt31MaxValue - 1;

pub const kOSRTargetOffset: i32 = 4 * kSystemPointerSize;

pub type CWasmEntryParameters = u32;
pub const kCodeEntry: CWasmEntryParameters = 0;
pub const kObjectRef: CWasmEntryParameters = 1;
pub const kArgumentsBuffer: CWasmEntryParameters = 2;
pub const kCEntryFp: CWasmEntryParameters = 3;
/// marker:
pub const kNumParameters: CWasmEntryParameters = 4;
