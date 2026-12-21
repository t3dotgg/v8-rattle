// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/script-inl.h, src/objects/script.cc, src/objects/script.h

use crate::include::v8_message::ScriptOriginOptions;
use crate::lib::algorithm::{Find, find_2};
use crate::lib::iterator::{cbegin, cend};
use crate::lib::memory::{DefaultDeleteArray, UniquePtrArray, default_delete, unique_ptr};
use crate::lib::string::string;
use crate::src::ast::ast::FunctionLiteral;
use crate::src::base::bit_field::{
    BIT_FIELD_SHIFT_10, BIT_FIELD_SHIFT_11, BIT_FIELD_SHIFT_12, BIT_FIELD_SHIFT_13, BIT_FIELD_SHIFT_4,
    BIT_FIELD_SHIFT_5, BIT_FIELD_SHIFT_9, BitField,
};
use crate::src::base::logging::{check, check_eq, check_ge, check_lt};
use crate::src::base::small_vector::{NewWithObject, SmallVector};
use crate::src::base::vector::Vector;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{ACQUIRE_LOAD, AllocationType, LanguageMode, RELAXED_LOAD, RELAXED_STORE};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles;
use crate::src::handles::handles::{DirectHandle, Handle_2, direct_handle_tagged};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::objects::hash_table;
use crate::src::objects::bit_field_group::{BitFieldGroup, New};
use crate::src::objects::casting::{cast, is_2};
use crate::src::objects::fixed_array::{ArrayList, FixedArray, WeakArrayList, WeakArrayListIterator, WeakFixedArray};
use crate::src::objects::heap_object::{
    AllocationWitness, HeapObject, is_scope_info, is_script_heap_object, is_shared_function_info_heap_object,
    is_string, is_string_heap_object,
};
use crate::src::objects::managed::{CppGCManaged, CppGCManagedBase, CppGCManagedPtr, TypeIdForManaged};
use crate::src::objects::objects::{CastTraitsSharedFunctionInfo, Object, WriteBarrierMode};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::is_undefined;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{ExternalOneByteString, ExternalTwoByteString, FlatContent, String, StringShape};
use crate::src::objects::struct_::Struct;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedSmi, TaggedUnion};
use crate::src::objects::tagged_field::{SmiBitFieldMember, TaggedMember};
use crate::src::objects::union::{Union, Union3};
use crate::src::roots::roots::{ReadOnlyRoots, get_read_only_roots};
use crate::src::tracing::traced_value::TracedValue;
use crate::src::utils::hex_format::format_bytes_to_hex;
use crate::src::utils::sha_256::{SIZE_OF_FORMATTED_SHA256_DIGEST, SIZE_OF_SHA256_DIGEST, sha256_hash};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::third_party::libc__::src::src::string::to_string_usize;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_fixed_array_heap_object};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Script {
    pub base: Struct,
    pub source: TaggedMember<Union<String, Undefined>>,
    pub name: TaggedMember<Object>,
    pub line_offset: TaggedMember<Smi>,
    pub column_offset: TaggedMember<Smi>,
    pub script_type: TaggedMember<Smi>,
    pub line_ends: TaggedMember<Union<Smi, FixedArray>>,
    pub id: TaggedMember<Smi>,
    pub eval_from_shared_or_wrapped_arguments: TaggedMember<Union3<FixedArray, SharedFunctionInfo, Undefined>>,
    pub eval_from_position: TaggedMember<Union<Smi, CppGCManagedBase>>,
    pub eval_from_scope_info: TaggedMember<Union<ScopeInfo, Undefined>>,
    pub infos: TaggedMember<Union<WeakFixedArray, WeakArrayList>>,
    pub compiled_lazy_function_positions: TaggedMember<Union<ArrayList, Undefined>>,
    pub flags: SmiBitFieldMember<ScriptFlags>,
    pub source_url: TaggedMember<Union<String, Undefined>>,
    pub source_mapping_url: TaggedMember<Object>,
    pub debug_id: TaggedMember<Union<String, Undefined>>,
    pub host_defined_options: TaggedMember<FixedArray>,
    pub source_hash: TaggedMember<Union<String, Undefined>>,
}

rt::derives!(Script, base: Struct);

/// Script types.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ScriptType {
    Native = 0,
    Extension = 1,
    Normal = 2,
    Wasm = 3,
    Inspector = 4,
}

/// Script compilation state.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ScriptCompilationState {
    Initial = 0,
    Compiled = 1,
}

/// Script compilation kinds.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CompilationKind {
    Host = 0,
    DirectEval = 1,
    IndirectEval = 2,
    FunctionConstructor = 3,
    Wrapped = 4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptFlags {
    pub base: BitFieldGroup<ScriptFlags, u32>,
}

rt::derives!(ScriptFlags, base: BitFieldGroup<ScriptFlags, u32>);

impl ScriptFlags {
    #[inline]
    pub unsafe fn compilation_kind(self) -> CompilationKind { self.get::<CompilationKind, 0, 3, 0, 0, 0>() }

    #[inline]
    pub unsafe fn with_compilation_kind(self, value: CompilationKind) -> Self {
        self.with::<CompilationKind, 0, 3, { <BitField<CompilationKind, 0, 3>>::MASK_COMPILATION_KIND }, 0, 0, 0, 0>(
            value,
        )
    }

    #[inline]
    pub unsafe fn compilation_state(self) -> ScriptCompilationState {
        self.get::<ScriptCompilationState, 3, 1, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_compilation_state(self, value: ScriptCompilationState) -> Self {
        self.with::<ScriptCompilationState, 3, 1, { <BitField<ScriptCompilationState, 3, 1>>::MASK_COMPILATION_STATE }, 0, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn is_repl_mode(self) -> bool { self.get::<bool, 4, 1, { <BitField<bool, 4, 1>>::MASK_BOOL }, 0, 0>() }

    #[inline]
    pub unsafe fn with_is_repl_mode(self, value: bool) -> Self {
        self.with::<bool, 4, 1, { <BitField<bool, 4, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_4 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn origin_options(self) -> i32 {
        self.get::<i32, 5, 4, { <BitField<i32, 5, 4>>::MASK_I32 }, { BIT_FIELD_SHIFT_5 }, 0>()
    }

    #[inline]
    pub unsafe fn with_origin_options(self, value: i32) -> Self {
        self.with::<i32, 5, 4, { <BitField<i32, 5, 4>>::MASK_I32 }, { <BitField<i32, 5, 4>>::MAX }, { BIT_FIELD_SHIFT_5 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn break_on_entry(self) -> bool { self.get::<bool, 9, 1, { <BitField<bool, 9, 1>>::MASK_BOOL }, 0, 0>() }

    #[inline]
    pub unsafe fn with_break_on_entry(self, value: bool) -> Self {
        self.with::<bool, 9, 1, { <BitField<bool, 9, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_9 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn produce_compile_hints(self) -> bool {
        self.get::<bool, 10, 1, { <BitField<bool, 10, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_produce_compile_hints(self, value: bool) -> Self {
        self.with::<bool, 10, 1, { <BitField<bool, 10, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_10 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn deserialized(self) -> bool { self.get::<bool, 11, 1, { <BitField<bool, 11, 1>>::MASK_BOOL }, 0, 0>() }

    #[inline]
    pub unsafe fn with_deserialized(self, value: bool) -> Self {
        self.with::<bool, 11, 1, { <BitField<bool, 11, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_11 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn outer_language_mode(self) -> LanguageMode {
        self.get::<LanguageMode, 12, 1, { <BitField<LanguageMode, 12, 1>>::MASK_LANGUAGE_MODE }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_outer_language_mode(self, value: LanguageMode) -> Self {
        self.with::<LanguageMode, 12, 1, { <BitField<LanguageMode, 12, 1>>::MASK_LANGUAGE_MODE }, 0, { BIT_FIELD_SHIFT_12 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn is_embedded(self) -> bool { self.get::<bool, 13, 1, { <BitField<bool, 13, 1>>::MASK_BOOL }, 0, 0>() }

    #[inline]
    pub unsafe fn with_is_embedded(self, value: bool) -> Self {
        self.with::<bool, 13, 1, { <BitField<bool, 13, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_13 }, 0, 0>(value)
    }
}

/// Carries information about a source position.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptPositionInfo {
    /// Zero-based line number.
    pub line: i32,
    /// Zero-based column number.
    pub column: i32,
    /// Position of first character in line.
    pub line_start: i32,
    /// Position of final linebreak character in line.
    pub line_end: i32,
}

impl ScriptPositionInfo {
    #[inline]
    pub unsafe fn new() -> Self { Self { line: -1, column: -1, line_start: -1, line_end: -1 } }
}

/// Specifies whether to add offsets to position infos.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OffsetFlag {
    NoOffset,
    WithOffset,
}

/// Iterate over all script objects on the heap.
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct ScriptIterator {
    pub iterator_bytes: [u8; 16],
}

impl ScriptIterator {
    #[inline(always)]
    pub unsafe fn iterator(&self) -> Ptr<WeakArrayListIterator> {
        Ptr::new(&raw const self.iterator_bytes as *mut WeakArrayListIterator)
    }
}

impl Script {
    /// Script ID used for temporary scripts, which shouldn't be added to the
    /// script list.
    pub const TEMPORARY_SCRIPT_ID: i32 = -2;
}

impl ScriptType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Native as i32 || number > Self::Inspector as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl ScriptCompilationState {
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Initial as i32 || number > Self::Compiled as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl CompilationKind {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Host as i32 || number > Self::Wrapped as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl ScriptFlags {
    #[inline]
    pub unsafe fn from_u32(p1: u32) -> Self { Self { base: BitFieldGroup::from_value(p1) } }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: BitFieldGroup::<Self, u32>::new() } }
}

rt::forward!(ScriptFlags as New<u32>: new(p1: u32) -> Self = Self::from_u32);

impl Script {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn construct(
        &self,
        witness: Ptr<AllocationWitness>,
        source: TaggedUnion<Union<String, Undefined>>,
        script_id: i32,
    ) {
        Struct::construct(self, witness.roots().script_map());
        self.source.construct_with_witness(witness, source);
        self.name.construct_from_read_only_2(witness.roots().undefined_value());
        self.line_offset.construct_from_smi(Smi::zero());
        self.column_offset.construct_from_smi(Smi::zero());
        self.script_type.construct_from_smi(Smi::from_enum_script_type(ScriptType::Normal));
        self.line_ends.construct::<TaggedObject>(Smi::zero());
        self.id.construct_from_smi(Smi::from_int(script_id));
        self.eval_from_shared_or_wrapped_arguments
            .construct_from_read_only::<_, TaggedUnion<Union3<FixedArray, SharedFunctionInfo, Undefined>>>(
                witness.roots().undefined_value(),
            );
        self.eval_from_position.construct::<TaggedObject>(Smi::zero());
        self.eval_from_scope_info
            .construct_from_read_only::<_, TaggedUnion<Union<ScopeInfo, Undefined>>>(witness.roots().undefined_value());
        self.infos.construct_from_read_only::<_, TaggedUnion<Union<WeakFixedArray, WeakArrayList>>>(
            witness.roots().empty_weak_fixed_array(),
        );
        self.compiled_lazy_function_positions
            .construct_from_read_only::<_, TaggedUnion<Union<ArrayList, Undefined>>>(witness.roots().undefined_value());
        self.flags.construct_script_flags(ScriptFlags::new(), RELAXED_STORE);
        self.source_url
            .construct_from_read_only::<_, TaggedUnion<Union<String, Undefined>>>(witness.roots().undefined_value());
        self.source_mapping_url.construct_from_read_only_2(witness.roots().undefined_value());
        self.debug_id
            .construct_from_read_only::<_, TaggedUnion<Union<String, Undefined>>>(witness.roots().undefined_value());
        self.host_defined_options
            .construct_from_read_only::<_, Tagged<FixedArray>>(witness.roots().empty_fixed_array());
        self.source_hash
            .construct_from_read_only::<_, TaggedUnion<Union<String, Undefined>>>(witness.roots().undefined_value());
    }

    #[inline]
    pub unsafe fn construct_with_old_script(
        &self,
        witness: Ptr<AllocationWitness>,
        old_script: Tagged<Self>,
        source: Tagged<String>,
        script_id: i32,
    ) {
        Struct::construct(self, witness.roots().script_map());
        self.source.construct_with_witness(witness, <TaggedUnion<Union<String, Undefined>>>::from_tagged(source));
        self.name.construct_with_witness(witness, old_script.name());
        self.line_offset.construct_from_smi(Smi::from_int(old_script.line_offset()));
        self.column_offset.construct_from_smi(Smi::from_int(old_script.column_offset()));
        self.script_type.construct_from_smi(Smi::from_enum_script_type(old_script.type_()));
        self.line_ends.construct::<TaggedObject>(Smi::zero());
        self.id.construct_from_smi(Smi::from_int(script_id));
        self.eval_from_shared_or_wrapped_arguments
            .construct_with_witness(witness, old_script.eval_from_shared_or_wrapped_arguments());
        self.eval_from_position.construct::<TaggedObject>(Smi::from_int(old_script.eval_from_position()));
        self.eval_from_scope_info.construct_with_witness(witness, old_script.eval_from_scope_info.load_2());
        self.infos.construct_from_read_only::<_, TaggedUnion<Union<WeakFixedArray, WeakArrayList>>>(
            witness.roots().empty_weak_fixed_array(),
        );
        self.compiled_lazy_function_positions
            .construct_from_read_only::<_, TaggedUnion<Union<ArrayList, Undefined>>>(witness.roots().undefined_value());
        self.flags.construct_script_flags(old_script.flags(), RELAXED_STORE);
        self.source_url
            .construct_from_read_only::<_, TaggedUnion<Union<String, Undefined>>>(witness.roots().undefined_value());
        self.source_mapping_url.construct_from_read_only_2(witness.roots().undefined_value());
        self.debug_id
            .construct_from_read_only::<_, TaggedUnion<Union<String, Undefined>>>(witness.roots().undefined_value());
        self.host_defined_options.construct_with_witness(witness, old_script.host_defined_options());
        self.source_hash
            .construct_from_read_only::<_, TaggedUnion<Union<String, Undefined>>>(witness.roots().undefined_value());
    }

    /// [source]: the script source.
    #[inline]
    pub unsafe fn source(&self) -> TaggedUnion<Union<String, Undefined>> { self.source.load_2() }

    #[inline]
    pub unsafe fn set_source(&self, value: TaggedUnion<Union<String, Undefined>>, mode: WriteBarrierMode) {
        self.source.store_heap_object_ptr(self.p().cast(), value, mode);
    }

    /// [name]: the script name.
    #[inline]
    pub unsafe fn name(&self) -> TaggedObject { self.name.load_object() }

    #[inline]
    pub unsafe fn set_name(&self, value: TaggedObject, mode: WriteBarrierMode) {
        self.name.store_object(self.p().cast(), value, mode);
    }

    /// [line_offset]: script line offset in resource from where it was extracted.
    #[inline]
    pub unsafe fn line_offset(&self) -> i32 { self.line_offset.load_smi().value() }

    #[inline]
    pub unsafe fn set_line_offset(&self, value: i32) {
        self.line_offset.store_smi(self.p().cast(), Smi::from_int(value), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    /// [column_offset]: script column offset in resource from where it was
    /// extracted.
    #[inline]
    pub unsafe fn column_offset(&self) -> i32 { self.column_offset.load_smi().value() }

    #[inline]
    pub unsafe fn set_column_offset(&self, value: i32) {
        self.column_offset.store_smi(self.p().cast(), Smi::from_int(value), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    /// [type]: the script type.
    #[inline]
    pub unsafe fn type_(&self) -> ScriptType { ScriptType::from_raw(self.script_type.load_smi().value()) }

    #[inline]
    pub unsafe fn set_type(&self, value: ScriptType) {
        self.script_type.store_smi(
            self.p().cast(),
            Smi::from_int(value as i32),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    /// [line_ends]: FixedArray of line ends positions.
    #[inline]
    pub unsafe fn line_ends(&self) -> TaggedUnion<Union<Smi, FixedArray>, TaggedObject> { self.line_ends.load_3() }

    #[inline]
    pub unsafe fn set_line_ends(
        &self,
        value: TaggedUnion<Union<Smi, FixedArray>, TaggedObject>,
        mode: WriteBarrierMode,
    ) {
        self.line_ends.store_heap_object_ptr_2(self.p().cast(), value, mode);
    }

    /// [id]: the script id.
    #[inline]
    pub unsafe fn id(&self) -> i32 { self.id.load_smi().value() }

    #[inline]
    pub unsafe fn set_id(&self, value: i32) {
        self.id.store_smi(self.p().cast(), Smi::from_int(value), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn eval_from_shared_or_wrapped_arguments(
        &self,
    ) -> TaggedUnion<Union3<FixedArray, SharedFunctionInfo, Undefined>> {
        self.eval_from_shared_or_wrapped_arguments.load_2()
    }

    #[inline]
    pub unsafe fn set_eval_from_shared_or_wrapped_arguments(
        &self,
        value: TaggedUnion<Union3<FixedArray, SharedFunctionInfo, Undefined>>,
        mode: WriteBarrierMode,
    ) {
        self.eval_from_shared_or_wrapped_arguments.store_heap_object_ptr(self.p().cast(), value, mode);
    }

    /// [wasm_breakpoint_infos]: the list of {BreakPointInfo} objects describing
    /// all WebAssembly breakpoints for modules/instances managed via this script.
    /// This must only be called if the type of this script is TYPE_WASM.
    #[inline]
    // DCHECK_EQ(type(), Type::Wasm);
    pub unsafe fn wasm_breakpoint_infos(&self) -> Tagged<FixedArray> {
        cast::<FixedArray, Union3<FixedArray, SharedFunctionInfo, Undefined>, _, _>(
            self.eval_from_shared_or_wrapped_arguments(),
        )
    }

    #[inline]
    pub unsafe fn set_wasm_breakpoint_infos(&self, value: Tagged<FixedArray>, mode: WriteBarrierMode) {
        rt::dcheck!(matches!(self.type_(), ScriptType::Wasm));
        self.set_eval_from_shared_or_wrapped_arguments(TaggedUnion::from_tagged(value), mode);
    }

    /// [wasm_native_module]: the wasm {NativeModule} this script belongs to.
    /// This must only be called if the type of this script is TYPE_WASM.
    #[inline]
    // DCHECK_EQ(type(), Type::Wasm);
    pub unsafe fn wasm_managed_native_module(&self) -> TaggedObject { self.eval_from_position.load_3().base }

    /// [wasm_weak_instance_list]: the list of all {WasmInstanceObject} being
    /// affected by breakpoints that are managed via this script.
    /// This must only be called if the type of this script is TYPE_WASM.
    #[inline]
    // DCHECK_EQ(type(), Type::Wasm);
    pub unsafe fn wasm_weak_instance_list(&self) -> Tagged<WeakArrayList> {
        cast::<WeakArrayList, Union<WeakFixedArray, WeakArrayList>, _, _>(self.infos.load_2())
    }

    #[inline]
    pub unsafe fn set_wasm_weak_instance_list(&self, value: Tagged<WeakArrayList>, mode: WriteBarrierMode) {
        rt::dcheck!(matches!(self.type_(), ScriptType::Wasm));
        self.infos.store_heap_object_ptr(
            self.p().cast(),
            <TaggedUnion<Union<WeakFixedArray, WeakArrayList>>>::from_tagged(value),
            mode,
        );
    }

    /// Whether the script is implicitly wrapped in a function.
    #[inline]
    pub unsafe fn is_wrapped(&self) -> bool {
        let is_wrapped = matches!(self.compilation_kind(), CompilationKind::Wrapped);
        rt::dcheck!(is_wrapped == is_fixed_array_heap_object(self.eval_from_shared_or_wrapped_arguments().base));
        is_wrapped
    }

    /// Whether the script was compiled via eval (direct or indirect).
    #[inline]
    pub unsafe fn is_eval(&self) -> bool {
        matches!(self.compilation_kind(), CompilationKind::DirectEval)
            || matches!(self.compilation_kind(), CompilationKind::IndirectEval)
    }

    /// Whether the script originated from an eval or Function constructor.
    #[inline]
    pub unsafe fn has_eval_origin(&self) -> bool {
        self.is_eval() || matches!(self.compilation_kind(), CompilationKind::FunctionConstructor)
    }

    /// Whether the script is a top-level host script.
    #[inline]
    pub unsafe fn is_host(&self) -> bool { matches!(self.compilation_kind(), CompilationKind::Host) }

    /// [outer_language_mode]: the lexical language mode of the enclosing scope.
    /// Encoded in the 'flags' field.
    #[inline]
    pub unsafe fn outer_language_mode(&self) -> LanguageMode { self.flags().outer_language_mode() }

    #[inline]
    pub unsafe fn set_outer_language_mode(&self, mode: LanguageMode) {
        self.set_flags(self.flags().with_outer_language_mode(mode));
    }

    /// Whether the eval_from_shared field is set with a shared function info
    /// for the eval site.
    #[inline]
    pub unsafe fn has_eval_from_shared(&self) -> bool {
        is_shared_function_info_heap_object(self.eval_from_shared_or_wrapped_arguments().base)
    }

    #[inline]
    pub unsafe fn set_wrapped_arguments(&self, value: Tagged<FixedArray>, mode: WriteBarrierMode) {
        rt::dcheck!(matches!(self.compilation_kind(), CompilationKind::Wrapped));
        rt::dcheck!(!self.has_eval_from_shared());
        self.set_eval_from_shared_or_wrapped_arguments(TaggedUnion::from_tagged(value), mode);
    }

    /// [wrapped_arguments]: for the list of arguments in a wrapped script.
    #[inline]
    // DCHECK(is_wrapped());
    pub unsafe fn wrapped_arguments(&self) -> Tagged<FixedArray> {
        cast::<FixedArray, Union3<FixedArray, SharedFunctionInfo, Undefined>, _, _>(
            self.eval_from_shared_or_wrapped_arguments(),
        )
    }

    /// [eval_from_position]: the source position in the code for the function
    /// from which eval was called, as positive integer. Or the code offset in the
    /// code from which eval was called, as negative integer.
    #[inline]
    // DCHECK_NE(type(), Type::Wasm);
    pub unsafe fn eval_from_position(&self) -> i32 {
        cast::<Smi, Union<Smi, CppGCManagedBase>, _, TaggedSmi>(self.eval_from_position.load_3()).value()
    }

    #[inline]
    pub unsafe fn set_eval_from_position(&self, value: i32) {
        rt::dcheck!(!matches!(self.type_(), ScriptType::Wasm));
        self.eval_from_position.store_heap_object_ptr_2(
            self.p().cast(),
            TaggedUnion::<Union<Smi, CppGCManagedBase>, TaggedObject>::from_tagged_smi(Smi::from_int(value)),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn eval_from_scope_info(&self) -> TaggedObject {
        TaggedObject::from_tagged_impl(self.eval_from_scope_info.load_2().base.base)
    }

    #[inline]
    pub unsafe fn has_eval_from_scope_info(&self) -> bool { is_scope_info(self.eval_from_scope_info()) }

    /// [infos]: weak fixed array containing all shared function infos and scope
    /// infos for eval created from this script.
    #[inline]
    pub unsafe fn infos(&self) -> Tagged<WeakFixedArray> {
        if matches!(self.type_(), ScriptType::Wasm) {
            return Tagged::from_tagged_read_only(get_read_only_roots().empty_weak_fixed_array());
        }
        cast::<WeakFixedArray, Union<WeakFixedArray, WeakArrayList>, _, _>(self.infos.load_2())
    }

    #[inline]
    pub unsafe fn set_infos(&self, value: Tagged<WeakFixedArray>, mode: WriteBarrierMode) {
        rt::dcheck!(!matches!(self.type_(), ScriptType::Wasm));
        self.infos.store_heap_object_ptr(
            self.p().cast(),
            <TaggedUnion<Union<WeakFixedArray, WeakArrayList>>>::from_tagged(value),
            mode,
        );
    }

    /// [break_on_entry] (wasm only): whether an instrumentation breakpoint is set
    /// for this script; this information will be transferred to existing and
    /// future instances to make sure that we stop before executing any code in
    /// this wasm module.
    #[inline]
    pub unsafe fn break_on_entry(&self) -> bool { self.flags().break_on_entry() }

    #[inline]
    pub unsafe fn set_break_on_entry(&self, value: bool) { self.set_flags(self.flags().with_break_on_entry(value)); }

    /// Read/write the raw 'flags' field. This uses relaxed atomic loads/stores
    /// because the flags are read by background compile threads and updated by the
    /// main thread.
    #[inline]
    pub unsafe fn flags(&self) -> ScriptFlags {
        // Use a relaxed load since background compile threads read the
        // {compilation_kind()} while the foreground thread might update e.g. the
        // {origin_options}.
        self.flags.relaxed_load()
    }

    #[inline]
    pub unsafe fn set_flags(&self, new_flags: ScriptFlags) { self.flags.relaxed_store(new_flags); }

    /// [compilation_kind]: how the script was compiled (host, direct/indirect
    /// eval, Function constructor, or wrapped). Encoded in the 'flags' field.
    #[inline]
    pub unsafe fn compilation_kind(&self) -> CompilationKind { self.flags().compilation_kind() }

    #[inline]
    pub unsafe fn set_compilation_kind(&self, kind: CompilationKind) {
        self.set_flags(self.flags().with_compilation_kind(kind));
    }

    /// [compilation_state]: determines whether the script has already been
    /// compiled. Encoded in the 'flags' field.
    #[inline]
    pub unsafe fn compilation_state(&self) -> ScriptCompilationState { self.flags().compilation_state() }

    #[inline]
    pub unsafe fn set_compilation_state(&self, state: ScriptCompilationState) {
        self.set_flags(self.flags().with_compilation_state(state));
    }

    #[inline]
    pub unsafe fn produce_compile_hints(&self) -> bool { self.flags().produce_compile_hints() }

    #[inline]
    pub unsafe fn set_produce_compile_hints(&self, produce_compile_hints: bool) {
        self.set_flags(self.flags().with_produce_compile_hints(produce_compile_hints));
    }

    #[inline]
    pub unsafe fn deserialized(&self) -> bool { self.flags().deserialized() }

    #[inline]
    pub unsafe fn set_deserialized(&self, value: bool) { self.set_flags(self.flags().with_deserialized(value)); }

    /// [is_embedded]: only ever set by the StartupSerializer for user scripts
    /// baked into a snapshot, and intentionally preserved through the code cache.
    /// Encoded in the 'flags' field.
    #[inline]
    pub unsafe fn is_embedded(&self) -> bool { self.flags().is_embedded() }

    #[inline]
    pub unsafe fn set_is_embedded(&self, value: bool) { self.set_flags(self.flags().with_is_embedded(value)); }

    /// [is_repl_mode]: whether this script originated from a REPL via debug
    /// evaluate and therefore has different semantics, e.g. re-declaring let.
    #[inline]
    pub unsafe fn is_repl_mode(&self) -> bool { self.flags().is_repl_mode() }

    #[inline]
    pub unsafe fn set_is_repl_mode(&self, value: bool) { self.set_flags(self.flags().with_is_repl_mode(value)); }

    /// [origin_options]: optional attributes set by the embedder via ScriptOrigin,
    /// and used by the embedder to make decisions about the script. V8 just passes
    /// this through. Encoded in the 'flags' field.
    #[inline]
    pub unsafe fn origin_options(&self) -> ScriptOriginOptions {
        ScriptOriginOptions::new(self.flags().origin_options())
    }

    #[inline]
    pub unsafe fn set_origin_options(&self, origin_options: ScriptOriginOptions) {
        self.set_flags(self.flags().with_origin_options(origin_options.flags()));
    }

    #[inline]
    pub unsafe fn compiled_lazy_function_positions(&self) -> TaggedUnion<Union<ArrayList, Undefined>> {
        self.compiled_lazy_function_positions.load_2()
    }

    #[inline]
    pub unsafe fn set_compiled_lazy_function_positions(
        &self,
        value: TaggedUnion<Union<ArrayList, Undefined>>,
        mode: WriteBarrierMode,
    ) {
        self.compiled_lazy_function_positions.store_heap_object_ptr(self.p().cast(), value, mode);
    }

    #[inline]
    pub unsafe fn source_url(&self) -> TaggedUnion<Union<String, Undefined>> { self.source_url.load_2() }

    #[inline]
    pub unsafe fn set_source_url(&self, value: TaggedUnion<Union<String, Undefined>>, mode: WriteBarrierMode) {
        self.source_url.store_heap_object_ptr(self.p().cast(), value, mode);
    }

    #[inline]
    pub unsafe fn source_mapping_url(&self) -> TaggedObject { self.source_mapping_url.load_object() }

    #[inline]
    pub unsafe fn set_source_mapping_url(&self, value: TaggedObject, mode: WriteBarrierMode) {
        self.source_mapping_url.store_object(self.p().cast(), value, mode);
    }

    #[inline]
    pub unsafe fn debug_id(&self) -> TaggedUnion<Union<String, Undefined>> { self.debug_id.load_2() }

    #[inline]
    pub unsafe fn set_debug_id(&self, value: TaggedUnion<Union<String, Undefined>>, mode: WriteBarrierMode) {
        self.debug_id.store_heap_object_ptr(self.p().cast(), value, mode);
    }

    #[inline]
    pub unsafe fn host_defined_options(&self) -> Tagged<FixedArray> { self.host_defined_options.load() }

    #[inline]
    pub unsafe fn set_host_defined_options(&self, value: Tagged<FixedArray>, mode: WriteBarrierMode) {
        self.host_defined_options.store(self.p().cast(), value, mode);
    }

    #[inline]
    pub unsafe fn source_hash(&self) -> TaggedUnion<Union<String, Undefined>> { self.source_hash.load_2() }

    #[inline]
    pub unsafe fn set_source_hash(&self, value: TaggedUnion<Union<String, Undefined>>, mode: WriteBarrierMode) {
        self.source_hash.store_heap_object_ptr(self.p().cast(), value, mode);
    }

    #[inline]
    pub unsafe fn has_line_ends(&self) -> bool { self.line_ends().ne(Smi::zero().base) }

    /// Initialize line_ends array with source code positions of line ends if
    /// it doesn't exist yet.
    #[inline]
    pub unsafe fn init_line_ends(isolate: Ptr<Isolate>, script: DirectHandle<Self>) {
        if script.has_line_ends() {
            return;
        }
        Self::init_line_ends_internal(isolate, script);
    }

    pub unsafe fn set_wasm_managed_native_module(&self, value: TaggedObject, mode: WriteBarrierMode) {
        rt::dcheck!(matches!(self.type_(), ScriptType::Wasm));
        self.eval_from_position.store_heap_object_ptr_2(
            self.p().cast(),
            cast::<Union<Smi, CppGCManagedBase>, Object, _, TaggedUnion<Union<Smi, CppGCManagedBase>, TaggedObject>>(
                value,
            ),
            mode,
        );
    }

    pub unsafe fn wasm_native_module(&self) -> CppGCManagedPtr<NativeModule> {
        cast::<CppGCManaged<NativeModule>, Object, _, Tagged<CppGCManaged<NativeModule>>>(
            self.wasm_managed_native_module(),
        )
        .ptr::<{ TypeIdForManaged::<NativeModule>::VALUE as u32 }>()
    }

    pub unsafe fn has_wasm_breakpoint_infos(&self) -> bool {
        matches!(self.type_(), ScriptType::Wasm)
            && *Ptr::to(&mut self.wasm_breakpoint_infos().ulength()).value_move() > 0
    }

    pub unsafe fn set_eval_from_scope_info(&self, value: TaggedObject, mode: WriteBarrierMode) {
        self.eval_from_scope_info.store_heap_object_ptr(
            self.p().cast(),
            cast::<Union<ScopeInfo, Undefined>, Object, _, TaggedUnion<Union<ScopeInfo, Undefined>>>(value),
            mode,
        );
    }

    /// If script source is an external string, check that the underlying
    /// resource is accessible. Otherwise, always return true.
    pub unsafe fn has_valid_source(&self) -> bool {
        let src = TaggedObject::from_tagged_impl(self.source().base.base);
        if !is_string(src) {
            return true;
        }
        let src_str = cast::<String, Object, _, Tagged<String>>(src);
        if !StringShape::new(src_str).is_external() {
            return true;
        }
        if src_str.is_one_byte_representation() {
            return !cast::<ExternalOneByteString, Object, _, Tagged<ExternalOneByteString>>(src).resource().is_null();
        } else if src_str.is_two_byte_representation() {
            return !cast::<ExternalTwoByteString, Object, _, Tagged<ExternalTwoByteString>>(src).resource().is_null();
        }
        true
    }

    /// If the script has a non-empty sourceURL comment.
    pub unsafe fn has_source_url_comment(&self) -> bool {
        is_string_heap_object(self.source_url().base)
            && cast::<String, Union<String, Undefined>, _, Tagged<String>>(self.source_url()).length() != 0
    }

    /// If the script has a non-empty sourceMappingURL comment.
    pub unsafe fn has_source_mapping_url_comment(&self) -> bool {
        is_string(self.source_mapping_url())
            && cast::<String, Object, _, Tagged<String>>(self.source_mapping_url()).length() != 0
    }

    /// Streaming compilation only attaches the source to the Script upon
    /// finalization. This predicate returns true, if this script may still be
    /// unfinalized.
    pub unsafe fn is_maybe_unfinalized(&self, isolate: Ptr<Isolate>) -> bool {
        // TODO(v8:12051): A more robust detection, e.g. with a dedicated sentinel
        // value.
        is_undefined(self.source().base)
            || cast::<String, Union<String, Undefined>, _, Tagged<String>>(self.source()).length() == 0
    }
}

pub unsafe fn to_string(type_: ScriptType) -> Ptr<i8> {
    match type_ {
        ScriptType::Native => c"native".p(),
        ScriptType::Extension => c"extension".p(),
        ScriptType::Normal => c"normal".p(),
        ScriptType::Wasm => c"wasm".p(),
        ScriptType::Inspector => c"inspector".p(),
    }
}

pub unsafe fn to_string_compilation_state(type_: ScriptCompilationState) -> Ptr<i8> {
    match type_ {
        ScriptCompilationState::Initial => c"initial".p(),
        ScriptCompilationState::Compiled => c"compiled".p(),
    }
}

pub unsafe fn to_string_compilation_kind(type_: CompilationKind) -> Ptr<i8> {
    match type_ {
        CompilationKind::Host => c"host".p(),
        CompilationKind::DirectEval => c"direct-eval".p(),
        CompilationKind::IndirectEval => c"indirect-eval".p(),
        CompilationKind::FunctionConstructor => c"function-constructor".p(),
        CompilationKind::Wrapped => c"wrapped".p(),
    }
}

impl Script {
    /// Look through the list of existing shared function infos to find one
    /// that matches the function literal. Return empty handle if not found.
    pub unsafe fn find_shared_function_info<IsolateT: Copy>(
        script: DirectHandle<Self>,
        isolate: Ptr<IsolateT>,
        function_literal: Ptr<FunctionLiteral>,
    ) -> MaybeHandle<SharedFunctionInfo>
    where
        Handle_2<SharedFunctionInfo>: NewWithObject<Tagged<SharedFunctionInfo>, Ptr<IsolateT>>,
    {
        // DCHECK(function_literal->shared_function_info().is_null());
        let function_literal_id = function_literal.function_literal_id();
        check_ge!(function_literal_id, 0, c"function_literal_id >= 0");
        // If this check fails, the problem is most probably the function id
        // renumbering done by AstFunctionLiteralIdReindexer; in particular, that
        // AstTraversalVisitor doesn't recurse properly in the construct which
        // triggers the mismatch.
        check_lt!(
            function_literal_id as u32,
            *Ptr::to(&mut script.infos().ulength()).value_move(),
            c"static_cast<uint32_t>(function_literal_id) < script->infos()->ulength().value()"
        );
        let shared = script.infos().get_with_acquire_load_tag(function_literal_id as u32, ACQUIRE_LOAD);
        let mut heap_object = TaggedHeapObject::new();
        if !shared.get_heap_object_with_result_weak(heap_object.p()) || is_undefined(heap_object) {
            return MaybeHandle::new();
        }
        let result = <Handle_2<SharedFunctionInfo> as NewWithObject<Tagged<SharedFunctionInfo>, Ptr<IsolateT>>>::new(
            cast::<SharedFunctionInfo, HeapObject, _, Tagged<SharedFunctionInfo>>(heap_object),
            isolate,
        );
        check!(
            is_2::<SharedFunctionInfo, _, _, CastTraitsSharedFunctionInfo, _>(result.deref()),
            c"Is<SharedFunctionInfo>(*result)"
        );
        check_eq!(
            result.start_position(),
            function_literal.start_position(),
            c"result->StartPosition() == function_literal->start_position()"
        );
        check_eq!(
            result.end_position(),
            function_literal.end_position(),
            c"result->EndPosition() == function_literal->end_position()"
        );
        check_eq!(
            result.function_literal_id(RELAXED_LOAD),
            function_literal.function_literal_id(),
            c"result->function_literal_id(kRelaxedLoad) == function_literal->function_literal_id()"
        );
        check_eq!(
            result.syntax_kind(),
            function_literal.syntax_kind(),
            c"result->syntax_kind() == function_literal->syntax_kind()"
        );
        check_eq!(result.kind(), function_literal.kind(), c"result->kind() == function_literal->kind()");
        function_literal.set_shared_function_info(result);
        MaybeHandle::from_handle(result)
    }

    pub unsafe fn init_line_ends_internal<IsolateT: Copy>(isolate: Ptr<IsolateT>, script: DirectHandle<Self>)
    where
        ReadOnlyRoots: hash_table::New<IsolateT>,
        DirectHandle<String>: handles::NewWithObject<Tagged<String>, IsolateT>,
        String: CalculateLineEnds<IsolateT>,
    {
        // DCHECK(!script->has_line_ends());
        // DCHECK(script->CanHaveLineEnds());
        let src_obj = TaggedObject::from_tagged_impl(script.source().base.base);
        if !is_string(src_obj) {
            // DCHECK(IsUndefined(src_obj));
            script.set_line_ends(
                TaggedUnion::from_tagged_read_only(
                    <ReadOnlyRoots as hash_table::New<IsolateT>>::new(isolate).empty_fixed_array(),
                ),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        } else {
            // DCHECK(IsString(src_obj));
            let src = <DirectHandle<String> as handles::NewWithObject<Tagged<String>, IsolateT>>::new(
                cast::<String, Object, _, Tagged<String>>(src_obj),
                isolate,
            );
            let array = <DirectHandle<FixedArray>>::from_handle(
                <String as CalculateLineEnds<IsolateT>>::calculate_line_ends(isolate, src, true),
            );
            script.set_line_ends(TaggedUnion::from_tagged(array.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
        // DCHECK(is_fixed_array(script->line_ends()));
        // DCHECK(script->has_line_ends());
    }
}

impl ScriptIterator {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        *self.iterator().m() = WeakArrayListIterator::new(isolate.heap_mut().script_list());
    }

    pub unsafe fn next(&self) -> Tagged<Script> {
        let o = TaggedObject::from_tagged_impl(self.iterator().next().base);
        if o.ne(TaggedObject::new().base) {
            return cast::<Script, Object, _, _>(o);
        }
        Tagged::new()
    }
}

impl Script {
    /// Retrieve source position from where eval was called.
    pub unsafe fn get_eval_position(isolate: Ptr<Isolate>, script: DirectHandle<Self>) -> i32 {
        // DCHECK(script->has_eval_origin());
        let mut position = script.eval_from_position();
        if position < 0 {
            // Due to laziness, the position may not have been translated from code
            // offset yet, which would be encoded as negative integer. In that case,
            // translate and set the position.
            if !script.has_eval_from_shared() {
                position = 0;
            } else {
                let shared = <DirectHandle<SharedFunctionInfo>>::with_object(script.eval_from_shared(), isolate);
                SharedFunctionInfo::ensure_source_positions_available(isolate, shared);
                position = shared.abstract_code(isolate).source_position(isolate, position.wrapping_neg());
            }
            rt::dcheck!(position >= 0);
            script.set_eval_from_position(position);
        }
        position
    }

    pub unsafe fn set_eval_from_shared(&self, shared: Tagged<SharedFunctionInfo>, mode: WriteBarrierMode) {
        rt::dcheck!(!self.is_wrapped());
        self.set_eval_from_shared_or_wrapped_arguments(TaggedUnion::from_tagged(shared), mode);
    }

    // DCHECK(has_eval_from_shared());
    pub unsafe fn eval_from_shared(&self) -> Tagged<SharedFunctionInfo> {
        cast::<SharedFunctionInfo, Union3<FixedArray, SharedFunctionInfo, Undefined>, _, _>(
            self.eval_from_shared_or_wrapped_arguments(),
        )
    }

    pub unsafe fn get_eval_origin(&self) -> Tagged<Self> {
        let mut origin_script = Tagged::from_ptr(self.p());
        while origin_script.has_eval_from_shared() {
            let maybe_script = origin_script.eval_from_shared().script();
            check!(is_script_heap_object(maybe_script), c"IsScript(maybe_script)");
            origin_script = cast::<Self, HeapObject, _, Tagged<Self>>(maybe_script);
        }
        origin_script
    }

    pub unsafe fn get_line_ends(&self, ret: Ptr<SmallVector<i32, 32>>, no_gc: Ptr<DisallowGarbageCollection>) {
        rt::dcheck!(!self.has_line_ends());
        let src_obj = TaggedObject::from_tagged_impl(self.source().base.base);
        if is_string(src_obj) {
            String::calculate_line_ends_vector_string(ret, cast::<String, Object, _, _>(src_obj), true, no_gc);
            return;
        }
        *ret.m() = rt::zeroed!(SmallVector<i32, 32>);
        ret.construct();
    }
}

pub trait CalculateLineEnds<IsolateT>: Sized {
    unsafe fn calculate_line_ends(
        isolate: Ptr<IsolateT>,
        src: DirectHandle<String>,
        include_ending_line: bool,
    ) -> Handle_2<FixedArray>;
}

impl Script {
    /// Will initialize the line ends if required.
    pub unsafe fn set_source_isolate(isolate: Ptr<Isolate>, script: DirectHandle<Self>, source: DirectHandle<String>) {
        script.set_source(TaggedUnion::from_tagged(source.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        if isolate.needs_source_positions() {
            Self::init_line_ends(isolate, script);
        } else if script.line_ends().eq(ReadOnlyRoots::from_isolate(isolate).empty_fixed_array().base.base.base) {
            // DCHECK(script->has_line_ends());
            script.set_line_ends(TaggedUnion::from_tagged_smi(Smi::zero()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            // DCHECK(!script->has_line_ends());
        }
    }

    /// Retrieves information about the given position, optionally with an offset.
    /// Returns false on failure, and otherwise writes into the given info object
    /// on success.
    /// The static method should is preferable for handlified callsites because it
    /// initializes the line ends array, avoiding expensive recomputations.
    /// The non-static version is not allocating and safe for unhandlified
    /// callsites.
    pub unsafe fn get_position_info_script(
        script: DirectHandle<Self>,
        position: i32,
        info: Ptr<ScriptPositionInfo>,
        offset_flag: OffsetFlag,
    ) -> bool {
        Self::init_line_ends(Isolate::Current(), script);
        script.get_position_info(position, info, offset_flag)
    }

    /// Tells whether this script should be subject to debugging, e.g. for
    /// - scope inspection
    /// - internal break points
    /// - coverage and type profile
    /// - error stack trace
    pub unsafe fn is_subject_to_debugging(&self) -> bool {
        match self.type_() {
            ScriptType::Normal | ScriptType::Wasm => true,
            ScriptType::Native | ScriptType::Inspector | ScriptType::Extension => false,
        }
    }

    pub unsafe fn is_user_java_script(&self) -> bool { matches!(self.type_(), ScriptType::Normal) }

    pub unsafe fn trace_script_rundown(&self) {
        let isolate = Isolate::Current();
        let context_value = isolate.native_context().debug_context_id().base;
        let context_id: i32 = if HeapObject::is_smi_object(context_value) { Smi::to_int(context_value) } else { 0 };
        rt::scoped!(unique_ptr<TracedValue, default_delete<TracedValue>>, value = TracedValue::create());
        value.set_integer(c"scriptId".p(), self.id());
        value.set_integer(c"executionContextId".p(), context_id);
        {
            rt::temp!(t, string);
            value.set_string(c"isolate".p(), {
                to_string_usize(t.p().raw(), isolate.debug().isolate_id());
                t.live()
            });
        }
        value.set_boolean(c"isModule".p(), self.origin_options().is_module());
        value.set_boolean(c"hasSourceUrl".p(), self.has_source_url_comment());
        if self.has_valid_source() {
            if self.has_source_url_comment() {
                value.set_string_str(
                    c"sourceUrl".p(),
                    rt::scoped(
                        cast::<String, Union<String, Undefined>, _, Tagged<String>>(self.source_url())
                            .to_c_string(Ptr::null()),
                    )
                    .0
                    .get(),
                );
            }
            if self.has_source_mapping_url_comment() {
                let source_map_url = cast::<String, Object, _, Tagged<String>>(self.source_mapping_url());
                // Source maps can be huge. Don't ever put a huge data url source map in
                // the trace. Also omit unusually large regular URLs.
                let max_source_map_url_length: i32 = 2048;
                if source_map_url.length() > max_source_map_url_length as u32 {
                    // Signal that there is a source map - clients may wish to request it by
                    // other means (such as via CDP) or otherwise warn that a source map was
                    // present but elided.
                    value.set_boolean(c"sourceMapUrlElided".p(), true);
                } else {
                    value.set_string_str(
                        c"sourceMapUrl".p(),
                        rt::scoped(source_map_url.to_c_string(Ptr::null())).0.get(),
                    );
                }
            }
        }
        if is_string(self.name()) {
            value.set_string_str(
                c"url".p(),
                rt::scoped(cast::<String, Object, _, Tagged<String>>(self.name()).to_c_string(Ptr::null())).0.get(),
            );
        }
    }

    pub unsafe fn trace_script_rundown_sources(&self) {
        let isolate = Isolate::Current();
        if !is_string_heap_object(self.source().base) {
            return;
        }
        let source = cast::<String, Union<String, Undefined>, _, Tagged<String>>(self.source());
        let script_id = self.id();
        let source_length = source.length() as i32;
        let source_max_length: i32 = 25000000; // 25mb
        let split_max_length: i32 = 1000000; // 1mb
        if source_length > source_max_length {
            rt::scoped!(unique_ptr<TracedValue, default_delete<TracedValue>>, value = TracedValue::create());
            {
                rt::temp!(t, string);
                value.set_string(c"isolate".p(), {
                    to_string_usize(t.p().raw(), isolate.debug().isolate_id());
                    t.live()
                });
            }
            value.set_integer(c"scriptId".p(), script_id);
            value.set_integer(c"length".p(), source_length);
            value.set_integer(c"limit".p(), source_max_length);
        } else if source_length <= split_max_length {
            rt::scoped!(unique_ptr<TracedValue, default_delete<TracedValue>>, value = TracedValue::create());
            {
                rt::temp!(t, string);
                value.set_string(c"isolate".p(), {
                    to_string_usize(t.p().raw(), isolate.debug().isolate_id());
                    t.live()
                });
            }
            value.set_integer(c"scriptId".p(), script_id);
            value.set_integer(c"length".p(), source_length);
            value.set_string_str(c"sourceText".p(), rt::scoped(source.to_c_string(Ptr::null())).0.get());
        } else {
            let split_count = source_length / split_max_length + 1;
            for i in 0..split_count {
                let begin = i * split_max_length;
                let length = split_max_length.min(source_length - begin);
                rt::scoped!(unique_ptr<TracedValue, default_delete<TracedValue>>, split_trace_value = TracedValue::create());
                split_trace_value.set_integer(c"splitIndex".p(), i);
                split_trace_value.set_integer(c"splitCount".p(), split_count);
                {
                    rt::temp!(t, string);
                    split_trace_value.set_string(c"isolate".p(), {
                        to_string_usize(t.p().raw(), isolate.debug().isolate_id());
                        t.live()
                    });
                }
                split_trace_value.set_integer(c"scriptId".p(), script_id);
                split_trace_value.set_string_str(
                    c"sourceText".p(),
                    rt::scoped(source.to_c_string_u32(begin as u32, length as u32, Ptr::null())).0.get(),
                );
            }
        }
    }

    pub unsafe fn add_position_info_offset(&self, info: Ptr<ScriptPositionInfo>, offset_flag: OffsetFlag) {
        // Add offsets if requested.
        if matches!(offset_flag, OffsetFlag::WithOffset) {
            if info.line == 0 {
                info.m().column = info.column.wrapping_add(self.column_offset());
            }
            info.m().line = info.line.wrapping_add(self.line_offset());
            // DCHECK_EQ(offset_flag, OffsetFlag::NoOffset);
        }
    }
}

pub unsafe fn get_position_info_slow_impl<Char: Copy>(
    source: Vector<Char>,
    mut position: i32,
    info: Ptr<ScriptPositionInfo>,
) -> bool
where
    Ptr<Char>: Find<i8>,
{
    // DCHECK(DisallowPositionInfoSlow::is_allowed());
    if position < 0 {
        position = 0;
    }
    let mut line: i32 = 0;
    let begin = cbegin(source);
    let end = cend(source);
    let mut line_begin = begin;
    while line_begin < end {
        let line_end = find_2(line_begin, end, Ptr::to(&mut (b'\n' as i8)));
        if position as isize <= rt::ptr_diff(line_end, begin) {
            info.m().line = line;
            info.m().column = rt::ptr_diff(begin.offset(position as isize), line_begin) as i32;
            info.m().line_start = rt::ptr_diff(line_begin, begin) as i32;
            info.m().line_end = rt::ptr_diff(line_end, begin) as i32;
            return true;
        }
        line = line.wrapping_add(1);
        line_begin = line_end.add(1);
    }
    false
}

pub unsafe fn get_position_info_slow(
    script: Tagged<Script>,
    position: i32,
    no_gc: Ptr<DisallowGarbageCollection>,
    info: Ptr<ScriptPositionInfo>,
) -> bool {
    if !is_string_heap_object(script.source().base) {
        return false;
    }
    let source = cast::<String, Union<String, Undefined>, _, Tagged<String>>(script.source());
    rt::local!(FlatContent, mut flat = source.get_flat_content(no_gc));
    if flat.is_one_byte() {
        get_position_info_slow_impl(flat.to_one_byte_vector(), position, info)
    } else {
        get_position_info_slow_impl(flat.to_uc16_vector(), position, info)
    }
}

pub unsafe fn get_line_end(vector: Ptr<SmallVector<i32, 32>>, line: i32) -> i32 { *vector.index(line as usize) }

pub unsafe fn get_line_end_fixed_array(array: Tagged<FixedArray>, line: i32) -> i32 {
    Smi::to_int(array.get(line as u32))
}

pub unsafe fn get_length(vector: Ptr<SmallVector<i32, 32>>) -> u32 { vector.size() as u32 }

pub unsafe fn get_length_fixed_array(array: Tagged<FixedArray>) -> u32 { *Ptr::to(&mut array.ulength()).value_move() }

pub unsafe fn get_line_ends_container_position_info_i32(
    ends: Ptr<SmallVector<i32, 32>>,
    mut position: i32,
    info: Ptr<ScriptPositionInfo>,
    no_gc: DisallowGarbageCollection,
) -> bool {
    let ends_len = get_length(ends);
    if ends_len == 0 {
        return false;
    }
    // Return early on invalid positions. Negative positions behave as if 0 was
    // passed, and positions beyond the end of the script return as failure.
    if position < 0 {
        position = 0;
    } else if position > get_line_end(ends, (ends_len - 1) as i32) {
        return false;
    }
    // Determine line number by doing a binary search on the line ends array.
    if get_line_end(ends, 0) >= position {
        info.m().line = 0;
        info.m().line_start = 0;
        info.m().column = position;
    } else {
        let mut left: i32 = 0;
        let mut right = (ends_len - 1) as i32;
        while right > 0 {
            // DCHECK_LE(left, right);
            let mid = left.wrapping_add(right.wrapping_sub(left) / 2);
            if position > get_line_end(ends, mid) {
                left = mid.wrapping_add(1);
            } else if position <= get_line_end(ends, mid.wrapping_sub(1)) {
                right = mid.wrapping_sub(1);
            } else {
                info.m().line = mid;
                break;
            }
        }
        // DCHECK(get_line_end(ends, info->line) >= position && get_line_end(ends, info->line - 1) < position);
        info.m().line_start = get_line_end(ends, info.line.wrapping_sub(1)).wrapping_add(1);
        info.m().column = position.wrapping_sub(info.line_start);
    }
    true
}

pub unsafe fn get_line_ends_container_position_info_fixed_array(
    ends: Ptr<Tagged<FixedArray>>,
    mut position: i32,
    info: Ptr<ScriptPositionInfo>,
    no_gc: DisallowGarbageCollection,
) -> bool {
    let ends_len = get_length_fixed_array(*ends);
    if ends_len == 0 {
        return false;
    }
    // Return early on invalid positions. Negative positions behave as if 0 was
    // passed, and positions beyond the end of the script return as failure.
    if position < 0 {
        position = 0;
    } else if position > get_line_end_fixed_array(*ends, (ends_len - 1) as i32) {
        return false;
    }
    // Determine line number by doing a binary search on the line ends array.
    if get_line_end_fixed_array(*ends, 0) >= position {
        info.m().line = 0;
        info.m().line_start = 0;
        info.m().column = position;
    } else {
        let mut left: i32 = 0;
        let mut right = (ends_len - 1) as i32;
        while right > 0 {
            // DCHECK_LE(left, right);
            let mid = left.wrapping_add(right.wrapping_sub(left) / 2);
            if position > get_line_end_fixed_array(*ends, mid) {
                left = mid.wrapping_add(1);
            } else if position <= get_line_end_fixed_array(*ends, mid.wrapping_sub(1)) {
                right = mid.wrapping_sub(1);
            } else {
                info.m().line = mid;
                break;
            }
        }
        // DCHECK(get_line_end(ends, info->line) >= position && get_line_end(ends, info->line - 1) < position);
        info.m().line_start = get_line_end_fixed_array(*ends, info.line.wrapping_sub(1)).wrapping_add(1);
        info.m().column = position.wrapping_sub(info.line_start);
    }
    true
}

impl Script {
    pub unsafe fn get_position_info_internal_i32(
        &self,
        ends: Ptr<SmallVector<i32, 32>>,
        position: i32,
        info: Ptr<ScriptPositionInfo>,
        no_gc: Ptr<DisallowGarbageCollection>,
    ) -> bool {
        if !get_line_ends_container_position_info_i32(ends, position, info, *no_gc) {
            return false;
        }
        // Line end is position of the linebreak character.
        info.m().line_end = get_line_end(ends, info.line);
        if info.line_end > 0 {
            // DCHECK(IsString(source()));
            let src = cast::<String, Union<String, Undefined>, _, Tagged<String>>(self.source());
            if src.length() >= info.line_end as u32 && src.get(info.line_end.wrapping_sub(1) as u32) == 13 {
                info.m().line_end = info.line_end.wrapping_sub(1);
            }
        }
        true
    }

    pub unsafe fn get_position_info_internal_fixed_array(
        &self,
        ends: Ptr<Tagged<FixedArray>>,
        position: i32,
        info: Ptr<ScriptPositionInfo>,
        no_gc: Ptr<DisallowGarbageCollection>,
    ) -> bool {
        if !get_line_ends_container_position_info_fixed_array(ends, position, info, *no_gc) {
            return false;
        }
        // Line end is position of the linebreak character.
        info.m().line_end = get_line_end_fixed_array(*ends, info.line);
        if info.line_end > 0 {
            // DCHECK(IsString(source()));
            let src = cast::<String, Union<String, Undefined>, _, Tagged<String>>(self.source());
            if src.length() >= info.line_end as u32 && src.get(info.line_end.wrapping_sub(1) as u32) == 13 {
                info.m().line_end = info.line_end.wrapping_sub(1);
            }
        }
        true
    }

    pub unsafe fn get_position_info(
        &self,
        position: i32,
        info: Ptr<ScriptPositionInfo>,
        offset_flag: OffsetFlag,
    ) -> bool {
        let no_gc = DisallowGarbageCollection::new();
        // For wasm, we use the byte offset as the column.
        if matches!(self.type_(), ScriptType::Wasm) {
            rt::dcheck!(0 <= position);
            rt::scoped!(CppGCManagedPtr<NativeModule>, native_module = self.wasm_native_module());
            let module = native_module.arrow_mut().module();
            if module.functions.empty() {
                return false;
            }
            info.m().line = 0;
            info.m().column = position;
            info.m().line_start = module.functions.index(0).code.offset() as i32;
            info.m().line_end = module.functions.back().code.end_offset() as i32;
            return true;
        }
        if !self.has_line_ends() {
            // Slow mode: we do not have line_ends. We have to iterate through source.
            if !get_position_info_slow(Tagged::from_ptr(self.p()), position, no_gc.p(), info) {
                return false;
            }
        } else {
            rt::dcheck!(self.has_line_ends());
            let ends = cast::<FixedArray, Union<Smi, FixedArray>, _, Tagged<FixedArray>>(self.line_ends());
            if !self.get_position_info_internal_fixed_array(ends.p(), position, info, no_gc.p()) {
                return false;
            }
        }
        self.add_position_info_offset(info, offset_flag);
        true
    }

    pub unsafe fn get_position_info_with_line_ends(
        &self,
        position: i32,
        info: Ptr<ScriptPositionInfo>,
        line_ends: Ptr<SmallVector<i32, 32>>,
        offset_flag: OffsetFlag,
    ) -> bool {
        let no_gc = DisallowGarbageCollection::new();
        if !self.get_position_info_internal_i32(line_ends, position, info, no_gc.p()) {
            return false;
        }
        self.add_position_info_offset(info, offset_flag);
        true
    }

    pub unsafe fn get_line_column_with_line_ends(
        position: i32,
        line: Ptr<i32>,
        column: Ptr<i32>,
        line_ends: Ptr<SmallVector<i32, 32>>,
    ) -> bool {
        let no_gc = DisallowGarbageCollection::new();
        let mut info = ScriptPositionInfo::new();
        if !get_line_ends_container_position_info_i32(line_ends, position, info.p(), no_gc) {
            *line.m() = -1;
            *column.m() = -1;
            return false;
        }
        *line.m() = info.line;
        *column.m() = info.column;
        true
    }

    /// Wrappers for get_position_info
    pub unsafe fn get_column_number_script(script: DirectHandle<Self>, code_pos: i32) -> i32 {
        let mut info = ScriptPositionInfo::new();
        Self::get_position_info_script(script, code_pos, info.p(), OffsetFlag::WithOffset);
        info.column
    }

    pub unsafe fn get_column_number(&self, code_pos: i32) -> i32 {
        let mut info = ScriptPositionInfo::new();
        self.get_position_info(code_pos, info.p(), OffsetFlag::WithOffset);
        info.column
    }

    pub unsafe fn get_line_number_script(script: DirectHandle<Self>, code_pos: i32) -> i32 {
        let mut info = ScriptPositionInfo::new();
        Self::get_position_info_script(script, code_pos, info.p(), OffsetFlag::WithOffset);
        info.line
    }

    pub unsafe fn get_line_number(&self, code_pos: i32) -> i32 {
        let mut info = ScriptPositionInfo::new();
        self.get_position_info(code_pos, info.p(), OffsetFlag::WithOffset);
        info.line
    }

    pub unsafe fn get_name_or_source_url(&self) -> TaggedObject {
        // Keep in sync with ScriptNameOrSourceURL in messages.js.
        if !is_undefined(self.source_url().base) {
            return TaggedObject::from_tagged_impl(self.source_url().base.base);
        }
        self.name()
    }

    pub unsafe fn get_script_hash(
        isolate: Ptr<Isolate>,
        script: DirectHandle<Self>,
        force_for_inspector: bool,
    ) -> DirectHandle<String> {
        if script.origin_options().is_opaque() && !force_for_inspector {
            return DirectHandle::from_handle_internalized_string(isolate.factory().empty_string());
        }
        let maybe_source_hash = TaggedObject::from_tagged_impl(script.source_hash().base.base);
        if is_string(maybe_source_hash) {
            let precomputed = <DirectHandle<String>>::with_object(
                cast::<String, Object, _, Tagged<String>>(maybe_source_hash),
                isolate,
            );
            if precomputed.length() > 0 {
                return precomputed;
            }
        }
        let maybe_script_source = TaggedObject::from_tagged_impl(script.source().base.base);
        if !is_string(maybe_script_source) {
            return DirectHandle::from_handle_internalized_string(isolate.factory().empty_string());
        }
        let src_text = direct_handle_tagged::<String, _, Handle_2<String>>(
            cast::<String, Object, _, Tagged<String>>(maybe_script_source),
            isolate,
        );
        rt::local!(formatted_hash, [i8; SIZE_OF_FORMATTED_SHA256_DIGEST]);
        rt::scoped!(UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>, string_val = src_text.to_c_string(Ptr::null()));
        let len: usize = rt::strlen(string_val.get());
        rt::local!(hash, [u8; SIZE_OF_SHA256_DIGEST]);
        sha256_hash(string_val.get().cast(), len, hash.cast());
        format_bytes_to_hex(formatted_hash.cast(), SIZE_OF_FORMATTED_SHA256_DIGEST, hash.cast(), SIZE_OF_SHA256_DIGEST);
        formatted_hash.m()[SIZE_OF_SHA256_DIGEST * 2] = 0;
        let result = <DirectHandle<String>>::from_handle(
            isolate.factory().new_string_from_ascii_checked(formatted_hash.cast(), AllocationType::Young),
        );
        script.set_source_hash(TaggedUnion::from_tagged(result.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        result
    }
}
