// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-constants.h

use crate::src::common::globals::SYSTEM_POINTER_SIZE;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

/// Binary encoding of the module header.
pub const WASM_MAGIC: u32 = 0x6d736100;

pub const WASM_VERSION: u32 = 1;

/// Binary encoding of value and heap types.
/// TODO(manoskouk): The spec now defines kWaitQueueCode as 0x68 which is the
/// same as CONT_REF_CODE. Fix it when the spec adjusts.
pub type ValueTypeCode = u8;
/// Current value types
pub const VOID_CODE: ValueTypeCode = 0x40;
/// -0x01
pub const I32_CODE: ValueTypeCode = 0x7f;
/// -0x02
pub const I64_CODE: ValueTypeCode = 0x7e;
/// -0x03
pub const F32_CODE: ValueTypeCode = 0x7d;
/// -0x04
pub const F64_CODE: ValueTypeCode = 0x7c;
/// -0x05
pub const S128_CODE: ValueTypeCode = 0x7b;
/// -0x08, packed type
pub const I8_CODE: ValueTypeCode = 0x78;
/// -0x09, packed type
pub const I16_CODE: ValueTypeCode = 0x77;
/// -0x0a, packed type
pub const F16_CODE: ValueTypeCode = 0x76;
/// -0x0c
pub const NO_EXN_CODE: ValueTypeCode = 0x74;
/// -0x0d
pub const NO_FUNC_CODE: ValueTypeCode = 0x73;
/// -0x0e
pub const NO_EXTERN_CODE: ValueTypeCode = 0x72;
/// -0x0f
pub const NONE_CODE: ValueTypeCode = 0x71;
/// -0x10
pub const FUNC_REF_CODE: ValueTypeCode = 0x70;
/// -0x11
pub const EXTERN_REF_CODE: ValueTypeCode = 0x6f;
/// -0x12
pub const ANY_REF_CODE: ValueTypeCode = 0x6e;
/// -0x13
pub const EQ_REF_CODE: ValueTypeCode = 0x6d;
/// -0x14
pub const I31_REF_CODE: ValueTypeCode = 0x6c;
/// -0x15
pub const STRUCT_REF_CODE: ValueTypeCode = 0x6b;
/// -0x16
pub const ARRAY_REF_CODE: ValueTypeCode = 0x6a;
/// -0x1c
pub const REF_CODE: ValueTypeCode = 0x64;
/// -0x1d
/// Non-finalized proposals below.
pub const REF_NULL_CODE: ValueTypeCode = 0x63;
/// -0x1e
pub const EXACT_CODE: ValueTypeCode = 0x62;
/// -0x17
pub const EXN_REF_CODE: ValueTypeCode = 0x69;
/// -0x18
pub const CONT_REF_CODE: ValueTypeCode = 0x68;
/// -0x0b
pub const NO_CONT_CODE: ValueTypeCode = 0x75;
/// -0x19
pub const STRING_REF_CODE: ValueTypeCode = 0x67;
/// -0x1a
pub const STRING_VIEW_WTF8_CODE: ValueTypeCode = 0x66;
/// -0x20
pub const STRING_VIEW_WTF16_CODE: ValueTypeCode = 0x60;
/// -0x1f
pub const STRING_VIEW_ITER_CODE: ValueTypeCode = 0x61;
/// The following two are tentative, waiting for spec finalization.
/// -0x24
pub const WAITQUEUE_REF_CODE: ValueTypeCode = 0x5c;
/// -0x25
pub const NO_WAITQUEUE_CODE: ValueTypeCode = 0x5b;
/// For decoding, we build an array for all heap types with these bounds:
/// Lowest assigned code.
pub const FIRST_HEAP_TYPE_CODE: ValueTypeCode = NO_WAITQUEUE_CODE;
/// Highest assigned code.
pub const LAST_HEAP_TYPE_CODE: ValueTypeCode = NO_CONT_CODE;

/// Binary encoding of type definitions.
pub const SHARED_FLAG_CODE: u8 = 0x65;

pub const WASM_FUNCTION_TYPE_CODE: u8 = 0x60;

pub const WASM_STRUCT_TYPE_CODE: u8 = 0x5f;

pub const WASM_ARRAY_TYPE_CODE: u8 = 0x5e;

pub const WASM_CONT_TYPE_CODE: u8 = 0x5d;

pub const WASM_SUBTYPE_CODE: u8 = 0x50;

pub const WASM_SUBTYPE_FINAL_CODE: u8 = 0x4f;

pub const WASM_RECURSIVE_TYPE_GROUP_CODE: u8 = 0x4e;

pub const WASM_DESCRIPTOR_CODE: u8 = 0x4d;

pub const WASM_DESCRIBES_CODE: u8 = 0x4c;

/// Binary encoding of import/export kinds.
pub const EXTERNAL_EXACT_BIT: u8 = 1 << 5;

pub type ImportExportKindCode = u8;
pub const EXTERNAL_FUNCTION: ImportExportKindCode = 0;
pub const EXTERNAL_TABLE: ImportExportKindCode = 1;
pub const EXTERNAL_MEMORY: ImportExportKindCode = 2;
pub const EXTERNAL_GLOBAL: ImportExportKindCode = 3;
pub const EXTERNAL_TAG: ImportExportKindCode = 4;
pub const EXTERNAL_EXACT_FUNCTION: ImportExportKindCode = EXTERNAL_FUNCTION | EXTERNAL_EXACT_BIT;

pub type CompactImportCode = u8;
pub const COMPACT_IMPORT_BY_MODULE: CompactImportCode = 0x7F;
pub const COMPACT_IMPORT_BY_MODULE_AND_TYPE: CompactImportCode = 0x7E;

/// The limits structure: valid for both memory and table limits.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LimitsFlags {
    NoMaximum = 0,
    WithMaximum = 1,
    SharedNoMaximum = 2,
    SharedWithMaximum = 3,
    Memory64NoMaximum = 4,
    Memory64WithMaximum = 5,
    Memory64SharedNoMaximum = 6,
    Memory64SharedWithMaximum = 7,
}

/// Flags for data and element segments.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SegmentFlags {
    /// Active segment with a memory/table index of zero.
    ActiveNoIndex = 0,
    /// Passive segment.
    Passive = 1,
    /// Active segment with a given memory/table index.
    ActiveWithIndex = 2,
}

/// Binary encoding of sections identifiers.
pub type SectionCode = i8;
/// code for unknown sections
pub const UNKNOWN_SECTION_CODE: SectionCode = 0;
/// Function signature declarations
pub const TYPE_SECTION_CODE: SectionCode = 1;
/// Import declarations
pub const IMPORT_SECTION_CODE: SectionCode = 2;
/// Function declarations
pub const FUNCTION_SECTION_CODE: SectionCode = 3;
/// Indirect function table and others
pub const TABLE_SECTION_CODE: SectionCode = 4;
/// Memory attributes
pub const MEMORY_SECTION_CODE: SectionCode = 5;
/// Global declarations
pub const GLOBAL_SECTION_CODE: SectionCode = 6;
/// Exports
pub const EXPORT_SECTION_CODE: SectionCode = 7;
/// Start function declaration
pub const START_SECTION_CODE: SectionCode = 8;
/// Elements section
pub const ELEMENT_SECTION_CODE: SectionCode = 9;
/// Function code
pub const CODE_SECTION_CODE: SectionCode = 10;
/// Data segments
pub const DATA_SECTION_CODE: SectionCode = 11;
/// Number of data segments
pub const DATA_COUNT_SECTION_CODE: SectionCode = 12;
/// Tag section
pub const TAG_SECTION_CODE: SectionCode = 13;
/// Stringref literal section
pub const STRING_REF_SECTION_CODE: SectionCode = 14;
/// The following sections are custom sections, and are identified using a
/// string rather than an integer. Their enumeration values are not guaranteed
/// to be consistent.
/// Name section (encoded as a string)
pub const NAME_SECTION_CODE: SectionCode = 15;
/// Source Map URL section
pub const SOURCE_MAPPING_URL_SECTION_CODE: SectionCode = 16;
/// DWARF section .debug_info
pub const DEBUG_INFO_SECTION_CODE: SectionCode = 17;
/// Section encoding the external symbol path
pub const EXTERNAL_DEBUG_INFO_SECTION_CODE: SectionCode = 18;
/// Unique build id to match the symbol file
pub const BUILD_ID_SECTION_CODE: SectionCode = 19;
/// Instruction trace section
pub const INST_TRACE_SECTION_CODE: SectionCode = 20;
/// Branch hints section
pub const BRANCH_HINTS_SECTION_CODE: SectionCode = 21;
/// Compilation priority section
pub const COMPILATION_PRIORITY_SECTION_CODE: SectionCode = 22;
/// Instruction frequencies section
pub const INST_FREQUENCIES_SECTION_CODE: SectionCode = 23;
/// Call targets section
pub const CALL_TARGETS_SECTION_CODE: SectionCode = 24;
/// Descriptors section
pub const DESCRIPTORS_SECTION_CODE: SectionCode = 25;
/// Helper values
pub const FIRST_SECTION_IN_MODULE: SectionCode = TYPE_SECTION_CODE;
pub const LAST_KNOWN_MODULE_SECTION: SectionCode = STRING_REF_SECTION_CODE;
pub const FIRST_UNORDERED_SECTION: SectionCode = DATA_COUNT_SECTION_CODE;

/// Names of custom sections.
pub static NAME_STRING: rt::Const<[i8; 5]> = rt::Const::new(rt::chars(b"name"));

pub static SOURCE_MAPPING_URL_STRING: rt::Const<[i8; 17]> = rt::Const::new(rt::chars(b"sourceMappingURL"));

pub static INST_TRACE_STRING: rt::Const<[i8; 25]> = rt::Const::new(rt::chars(b"metadata.code.trace_inst"));

pub static BRANCH_HINTS_STRING: rt::Const<[i8; 26]> = rt::Const::new(rt::chars(b"metadata.code.branch_hint"));

/// TODO(miladfarca): remove once switched to using Clang.
pub static COMPILATION_PRIORITY_STRING: rt::Const<[i8; 35]> =
    rt::Const::new(rt::chars(b"metadata.code.compilation_priority"));

pub static INSTRUCTION_FREQUENCIES_STRING: rt::Const<[i8; 25]> = rt::Const::new(rt::chars(b"metadata.code.instr_freq"));

pub static CALL_TARGETS_STRING: rt::Const<[i8; 27]> = rt::Const::new(rt::chars(b"metadata.code.call_targets"));

pub static DEBUG_INFO_STRING: rt::Const<[i8; 12]> = rt::Const::new(rt::chars(b".debug_info"));

pub static EXTERNAL_DEBUG_INFO_STRING: rt::Const<[i8; 20]> = rt::Const::new(rt::chars(b"external_debug_info"));

pub static BUILD_ID_STRING: rt::Const<[i8; 9]> = rt::Const::new(rt::chars(b"build_id"));

/// Binary encoding of name section kinds.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NameSectionKindCode {
    ModuleCode = 0,
    FunctionCode = 1,
    LocalCode = 2,
    /// https://github.com/WebAssembly/extended-name-section/
    LabelCode = 3,
    TypeCode = 4,
    TableCode = 5,
    MemoryCode = 6,
    GlobalCode = 7,
    ElementSegmentCode = 8,
    DataSegmentCode = 9,
    /// https://github.com/WebAssembly/gc/issues/193
    FieldCode = 10,
    /// https://github.com/WebAssembly/exception-handling/pull/213
    TagCode = 11,
}

impl NameSectionKindCode {
    // The one with this number, if there is one.
    #[inline(always)]
    pub const fn try_from_raw(number: u8) -> Option<Self> {
        if number > Self::TagCode as u8 {
            return None;
        }
        Some(unsafe { std::mem::transmute(number) })
    }
}

pub type CatchKind = u8;
pub const CATCH: CatchKind = 0;
pub const CATCH_REF: CatchKind = 1;
pub const CATCH_ALL: CatchKind = 2;
pub const CATCH_ALL_REF: CatchKind = 3;
pub const LAST_CATCH_KIND: CatchKind = CATCH_ALL_REF;

pub type SwitchKind = u8;
pub const ON_SUSPEND: SwitchKind = 0;
pub const SWITCH: SwitchKind = 1;
pub const LAST_SWITCH_KIND: SwitchKind = SWITCH;

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MemoryOrdering {
    AtomicSeqCst,
    AtomicAcqRel,
}

pub const WASM_PAGE_SIZE: usize = 0x10000;

pub const WASM_PAGE_SIZE_LOG2: u32 = 16;

const _: () = assert!(WASM_PAGE_SIZE == 1 << WASM_PAGE_SIZE_LOG2, "consistency");

pub const EXCEPTION_ATTRIBUTE: u32 = 0;

pub const ANONYMOUS_FUNC_INDEX: i32 = -1;

/// This needs to survive round-tripping through a Smi without changing
/// its value.
pub const INVALID_CANONICAL_INDEX: u32 = u32::MAX;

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
pub const GENERIC_WRAPPER_BUDGET: u32 = 1000;

/// The minimum length of supertype arrays for wasm-gc types. Having a size > 0
/// gives up some module size for faster access to the supertypes.
pub const MINIMUM_SUPERTYPE_ARRAY_SIZE: u32 = 3;

/// Maximum number of call targets tracked per call.
pub const MAX_POLYMORPHISM: i32 = 4;

/// A struct field beyond this limit needs an explicit null check (trapping null
/// access not guaranteed to behave properly).
/// LINT.IfChange(WasmMaxFieldIndexImplicitNullCheck)
pub const MAX_STRUCT_FIELD_INDEX_FOR_IMPLICIT_NULL_CHECK: i32 = 4000;

// LINT.ThenChange(/test/mjsunit/wasm/large-struct.js:WasmMaxFieldIndexImplicitNullCheck)

/// Compilation-hints proposal: This optimization-priority value signifies that
/// the function is only executed once, thus we only compile it eagerly with the
/// baseline tier. Greater values are not supported.
pub const OPTIMIZATION_PRIORITY_EXECUTED_ONCE_SENTINEL: i32 = 127;

/// Compilation-hints proposal: This value signifies that an optimization
/// priority was not specified.
pub const OPTIMIZATION_PRIORITY_NOT_SPECIFIED_SENTINEL: i32 = -1;

pub static OPTIMIZATION_PRIORITY_NOT_SPECIFIED_SENTINEL_STATIC: rt::Const<i32> =
    rt::Const::new(OPTIMIZATION_PRIORITY_NOT_SPECIFIED_SENTINEL);

/// Numeric limits for i31ref.
pub const INT31_MAX_VALUE: i32 = 0x3fffffff;

pub const INT31_MIN_VALUE: i32 = -INT31_MAX_VALUE - 1;

pub const OSR_TARGET_OFFSET: i32 = 4 * SYSTEM_POINTER_SIZE;

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CWasmEntryParameters {
    CodeEntry,
    ObjectRef,
    ArgumentsBuffer,
    CEntryFp,
    /// marker:
    NumParameters,
}
