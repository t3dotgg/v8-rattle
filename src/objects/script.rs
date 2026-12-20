// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/script-inl.h, src/objects/script.cc, src/objects/script.h

use crate::include::v8_message::ScriptOriginOptions;
use crate::lib::algorithm::{FindGenericClosure, find};
use crate::lib::iterator::{cbegin, cend};
use crate::lib::memory::{UniquePtrArray_2, allocator, default_delete, unique_ptr};
use crate::lib::string::string;
use crate::lib::type_traits::CallWithArgsAndArgs;
use crate::lib::vector::vector;
use crate::src::ast::ast::FunctionLiteral;
use crate::src::base::bit_field::{
    BIT_FIELD_SHIFT_10, BIT_FIELD_SHIFT_11, BIT_FIELD_SHIFT_12, BIT_FIELD_SHIFT_13, BIT_FIELD_SHIFT_4,
    BIT_FIELD_SHIFT_5, BIT_FIELD_SHIFT_9, BitField,
};
use crate::src::base::logging::{check, check_eq, check_ge, check_lt_2, v8_fatal};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::base::vector::ConstVector;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    ACQUIRE_LOAD, AllocationType, HeapObjectReferenceType, LanguageMode, RELAXED_LOAD, RELAXED_STORE,
};
use crate::src::copies::base::logging::{cmp_eq_impl_function_kind, cmp_eq_impl_function_syntax_kind};
use crate::src::copies::base::small_vector::INLINE_SIZE_32;
use crate::src::debug::debug::Debug;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles;
use crate::src::handles::handles::{DirectHandle, Handle, direct_handle_tagged};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::{ConstructWithOldScript, ConstructWithSource, FactoryBase};
use crate::src::heap::heap::Heap;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::bit_field_group::{BitFieldGroup, New};
use crate::src::objects::casting::{cast, is_2};
use crate::src::objects::contexts::Context;
use crate::src::objects::fixed_array::{
    ArrayList, FixedArray, TaggedArrayBase, WeakArrayList, WeakArrayListIterator, WeakFixedArray,
};
use crate::src::objects::fixed_array_base::FixedArrayBase;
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
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::{MaybeObject, Union, Union3};
use crate::src::roots::roots::{ReadOnlyRoots, get_read_only_roots};
use crate::src::tracing::traced_value::TracedValue;
use crate::src::utils::hex_format::format_bytes_to_hex;
use crate::src::utils::sha_256::{SIZE_OF_FORMATTED_SHA256_DIGEST, SIZE_OF_SHA256_DIGEST, sha256_hash};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_module::WasmFunction;
use crate::third_party::libc__::src::src::string::to_string_usize;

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

impl ScriptFlags {
    #[inline]
    pub unsafe fn compilation_kind(self) -> CompilationKind { self.base.get::<CompilationKind, 0, 3, 0, 0, 0, 0>() }

    #[inline]
    pub unsafe fn with_compilation_kind(self, value: CompilationKind) -> Self {
        self.base
            .with::<CompilationKind, 0, 3, { <BitField<CompilationKind, 0, 3>>::MASK_COMPILATION_KIND }, 0, 0, 0, 0>(
                value,
            )
    }

    #[inline]
    pub unsafe fn compilation_state(self) -> ScriptCompilationState {
        self.base.get::<ScriptCompilationState, 3, 1, 0, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_compilation_state(self, value: ScriptCompilationState) -> Self {
        self.base.with_compilation_state(value)
    }

    #[inline]
    pub unsafe fn is_repl_mode(self) -> bool {
        self.base.get::<bool, 4, 1, { <BitField<bool, 4, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_is_repl_mode(self, value: bool) -> Self {
        self.base.with::<bool, 4, 1, { <BitField<bool, 4, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_4 }, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn origin_options(self) -> i32 {
        self.base.get::<i32, 5, 4, { <BitField<i32, 5, 4>>::MASK_I32 }, { BIT_FIELD_SHIFT_5 }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_origin_options(self, value: i32) -> Self {
        self.base.with_i32::<5, 4, { <BitField<i32, 5, 4>>::MASK_I32 }, { <BitField<i32, 5, 4>>::MAX }, { BIT_FIELD_SHIFT_5 }>(value)
    }

    #[inline]
    pub unsafe fn break_on_entry(self) -> bool {
        self.base.get::<bool, 9, 1, { <BitField<bool, 9, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_break_on_entry(self, value: bool) -> Self {
        self.base.with::<bool, 9, 1, { <BitField<bool, 9, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_9 }, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn produce_compile_hints(self) -> bool {
        self.base.get::<bool, 10, 1, { <BitField<bool, 10, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_produce_compile_hints(self, value: bool) -> Self {
        self.base.with::<bool, 10, 1, { <BitField<bool, 10, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_10 }, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn deserialized(self) -> bool {
        self.base.get::<bool, 11, 1, { <BitField<bool, 11, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_deserialized(self, value: bool) -> Self {
        self.base.with::<bool, 11, 1, { <BitField<bool, 11, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_11 }, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn outer_language_mode(self) -> LanguageMode {
        self.base.get::<LanguageMode, 12, 1, { <BitField<LanguageMode, 12, 1>>::MASK_LANGUAGE_MODE }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_outer_language_mode(self, value: LanguageMode) -> Self {
        self.base
            .with_language_mode::<12, { <BitField<LanguageMode, 12, 1>>::MASK_LANGUAGE_MODE }, { BIT_FIELD_SHIFT_12 }>(
                value,
            )
    }

    #[inline]
    pub unsafe fn is_embedded(self) -> bool {
        self.base.get::<bool, 13, 1, { <BitField<bool, 13, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_is_embedded(self, value: bool) -> Self {
        self.base.with::<bool, 13, 1, { <BitField<bool, 13, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_13 }, 0, 0, 0>(value)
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
    pub unsafe fn iterator(&self) -> *mut WeakArrayListIterator {
        &raw const self.iterator_bytes as *mut WeakArrayListIterator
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
    pub unsafe fn from_u32(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::from_value(p1) } }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: BitFieldGroup::<Self, u32>::new() } }
}

rt::forward!(ScriptFlags as New<u32>: new(p1: u32) -> Self = Self::from_u32);

impl Script {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        witness: *const AllocationWitness,
        source: TaggedUnion<Union<String, Undefined>>,
        script_id: i32,
    ) {
        Struct::construct(this as *mut Struct, AllocationWitness::roots(witness).script_map());
        <TaggedMember<Union<String, Undefined>>>::construct_with_witness::<TaggedUnion<Union<String, Undefined>>>(
            &raw mut (*this).source,
            witness,
            source,
        );
        <TaggedMember<Object>>::construct_from_read_only_2::<Undefined>(
            &raw mut (*this).name,
            AllocationWitness::roots(witness).undefined_value(),
        );
        <TaggedMember<Smi>>::construct_from_smi(&raw mut (*this).line_offset, Smi::zero());
        <TaggedMember<Smi>>::construct_from_smi(&raw mut (*this).column_offset, Smi::zero());
        <TaggedMember<Smi>>::construct_from_smi(
            &raw mut (*this).script_type,
            Smi::from_enum_script_type(ScriptType::Normal),
        );
        <TaggedMember<Union<Smi, FixedArray>>>::construct::<TaggedObject>(&raw mut (*this).line_ends, Smi::zero());
        <TaggedMember<Smi>>::construct_from_smi(&raw mut (*this).id, Smi::from_int(script_id));
        <TaggedMember<Union3<FixedArray, SharedFunctionInfo, Undefined>>>::construct_from_read_only::<
            Undefined,
            TaggedUnion<Union3<FixedArray, SharedFunctionInfo, Undefined>>,
        >(
            &raw mut (*this).eval_from_shared_or_wrapped_arguments, AllocationWitness::roots(witness).undefined_value()
        );
        <TaggedMember<Union<Smi, CppGCManagedBase>>>::construct::<TaggedObject>(
            &raw mut (*this).eval_from_position,
            Smi::zero(),
        );
        <TaggedMember<Union<ScopeInfo, Undefined>>>::construct_from_read_only::<
            Undefined,
            TaggedUnion<Union<ScopeInfo, Undefined>>,
        >(&raw mut (*this).eval_from_scope_info, AllocationWitness::roots(witness).undefined_value());
        <TaggedMember<Union<WeakFixedArray, WeakArrayList>>>::construct_from_read_only::<
            WeakFixedArray,
            TaggedUnion<Union<WeakFixedArray, WeakArrayList>>,
        >(&raw mut (*this).infos, AllocationWitness::roots(witness).empty_weak_fixed_array());
        <TaggedMember<Union<ArrayList, Undefined>>>::construct_from_read_only::<
            Undefined,
            TaggedUnion<Union<ArrayList, Undefined>>,
        >(
            &raw mut (*this).compiled_lazy_function_positions, AllocationWitness::roots(witness).undefined_value()
        );
        SmiBitFieldMember::<ScriptFlags>::construct_script_flags(
            &raw mut (*this).flags,
            ScriptFlags::new(),
            RELAXED_STORE,
        );
        <TaggedMember<Union<String, Undefined>>>::construct_from_read_only::<
            Undefined,
            TaggedUnion<Union<String, Undefined>>,
        >(&raw mut (*this).source_url, AllocationWitness::roots(witness).undefined_value());
        <TaggedMember<Object>>::construct_from_read_only_2::<Undefined>(
            &raw mut (*this).source_mapping_url,
            AllocationWitness::roots(witness).undefined_value(),
        );
        <TaggedMember<Union<String, Undefined>>>::construct_from_read_only::<
            Undefined,
            TaggedUnion<Union<String, Undefined>>,
        >(&raw mut (*this).debug_id, AllocationWitness::roots(witness).undefined_value());
        <TaggedMember<FixedArray>>::construct_from_read_only::<FixedArray, Tagged<FixedArray>>(
            &raw mut (*this).host_defined_options,
            AllocationWitness::roots(witness).empty_fixed_array(),
        );
        <TaggedMember<Union<String, Undefined>>>::construct_from_read_only::<
            Undefined,
            TaggedUnion<Union<String, Undefined>>,
        >(&raw mut (*this).source_hash, AllocationWitness::roots(witness).undefined_value());
    }
}

rt::forward!(Script as ConstructWithSource<TaggedUnion<Union<String, Undefined>>, i32>: construct(this: *mut Self, witness: *const AllocationWitness, source: TaggedUnion<Union<String, Undefined>>, script_id: i32) = Self::construct);

impl Script {
    #[inline]
    pub unsafe fn construct_with_old_script(
        this: *mut Self,
        witness: *const AllocationWitness,
        old_script: Tagged<Self>,
        source: Tagged<String>,
        script_id: i32,
    ) {
        Struct::construct(this as *mut Struct, AllocationWitness::roots(witness).script_map());
        <TaggedMember<Union<String, Undefined>>>::construct_with_witness::<TaggedUnion<Union<String, Undefined>>>(
            &raw mut (*this).source,
            witness,
            <TaggedUnion<Union<String, Undefined>>>::from_tagged::<String>(source),
        );
        <TaggedMember<Object>>::construct_with_witness::<TaggedObject>(
            &raw mut (*this).name,
            witness,
            Self::name(old_script.arrow()),
        );
        <TaggedMember<Smi>>::construct_from_smi(
            &raw mut (*this).line_offset,
            Smi::from_int(Self::line_offset(old_script.arrow())),
        );
        <TaggedMember<Smi>>::construct_from_smi(
            &raw mut (*this).column_offset,
            Smi::from_int(Self::column_offset(old_script.arrow())),
        );
        <TaggedMember<Smi>>::construct_from_smi(
            &raw mut (*this).script_type,
            Smi::from_enum_script_type(Self::type_(old_script.arrow())),
        );
        <TaggedMember<Union<Smi, FixedArray>>>::construct::<TaggedObject>(&raw mut (*this).line_ends, Smi::zero());
        <TaggedMember<Smi>>::construct_from_smi(&raw mut (*this).id, Smi::from_int(script_id));
        <TaggedMember<Union3<FixedArray, SharedFunctionInfo, Undefined>>>::construct_with_witness::<
            TaggedUnion<Union3<FixedArray, SharedFunctionInfo, Undefined>>,
        >(
            &raw mut (*this).eval_from_shared_or_wrapped_arguments,
            witness,
            Self::eval_from_shared_or_wrapped_arguments(old_script.arrow()),
        );
        <TaggedMember<Union<Smi, CppGCManagedBase>>>::construct::<TaggedObject>(
            &raw mut (*this).eval_from_position,
            Smi::from_int(Self::eval_from_position(old_script.arrow())),
        );
        <TaggedMember<Union<ScopeInfo, Undefined>>>::construct_with_witness::<TaggedUnion<Union<ScopeInfo, Undefined>>>(
            &raw mut (*this).eval_from_scope_info,
            witness,
            (*old_script.arrow()).eval_from_scope_info.load_2(),
        );
        <TaggedMember<Union<WeakFixedArray, WeakArrayList>>>::construct_from_read_only::<
            WeakFixedArray,
            TaggedUnion<Union<WeakFixedArray, WeakArrayList>>,
        >(&raw mut (*this).infos, AllocationWitness::roots(witness).empty_weak_fixed_array());
        <TaggedMember<Union<ArrayList, Undefined>>>::construct_from_read_only::<
            Undefined,
            TaggedUnion<Union<ArrayList, Undefined>>,
        >(
            &raw mut (*this).compiled_lazy_function_positions, AllocationWitness::roots(witness).undefined_value()
        );
        SmiBitFieldMember::<ScriptFlags>::construct_script_flags(
            &raw mut (*this).flags,
            Self::flags(old_script.arrow()),
            RELAXED_STORE,
        );
        <TaggedMember<Union<String, Undefined>>>::construct_from_read_only::<
            Undefined,
            TaggedUnion<Union<String, Undefined>>,
        >(&raw mut (*this).source_url, AllocationWitness::roots(witness).undefined_value());
        <TaggedMember<Object>>::construct_from_read_only_2::<Undefined>(
            &raw mut (*this).source_mapping_url,
            AllocationWitness::roots(witness).undefined_value(),
        );
        <TaggedMember<Union<String, Undefined>>>::construct_from_read_only::<
            Undefined,
            TaggedUnion<Union<String, Undefined>>,
        >(&raw mut (*this).debug_id, AllocationWitness::roots(witness).undefined_value());
        <TaggedMember<FixedArray>>::construct_with_witness::<Tagged<FixedArray>>(
            &raw mut (*this).host_defined_options,
            witness,
            Self::host_defined_options(old_script.arrow()),
        );
        <TaggedMember<Union<String, Undefined>>>::construct_from_read_only::<
            Undefined,
            TaggedUnion<Union<String, Undefined>>,
        >(&raw mut (*this).source_hash, AllocationWitness::roots(witness).undefined_value());
    }
}

rt::forward!(Script as ConstructWithOldScript<Tagged<Script>, Tagged<String>, i32>: construct(this: *mut Self, witness: *const AllocationWitness, old_script: Tagged<Script>, source: Tagged<String>, script_id: i32) = Self::construct_with_old_script);

impl Script {
    /// [source]: the script source.
    #[inline]
    pub unsafe fn source(this: *const Self) -> TaggedUnion<Union<String, Undefined>> { (*this).source.load_2() }

    #[inline]
    pub unsafe fn set_source(this: *mut Self, value: TaggedUnion<Union<String, Undefined>>, mode: WriteBarrierMode) {
        <TaggedMember<Union<String, Undefined>>>::store_heap_object_ptr(
            &raw mut (*this).source,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    /// [name]: the script name.
    #[inline]
    pub unsafe fn name(this: *const Self) -> TaggedObject { (*this).name.load_object() }

    #[inline]
    pub unsafe fn set_name(this: *mut Self, value: TaggedObject, mode: WriteBarrierMode) {
        <TaggedMember<Object>>::store_object(&raw mut (*this).name, this as *mut HeapObject, value, mode);
    }

    /// [line_offset]: script line offset in resource from where it was extracted.
    #[inline]
    pub unsafe fn line_offset(this: *const Self) -> i32 { (*this).line_offset.load_smi().value() }

    #[inline]
    pub unsafe fn set_line_offset(this: *mut Self, value: i32) {
        <TaggedMember<Smi>>::store_smi(
            &raw mut (*this).line_offset,
            this as *mut HeapObject,
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    /// [column_offset]: script column offset in resource from where it was
    /// extracted.
    #[inline]
    pub unsafe fn column_offset(this: *const Self) -> i32 { (*this).column_offset.load_smi().value() }

    #[inline]
    pub unsafe fn set_column_offset(this: *mut Self, value: i32) {
        <TaggedMember<Smi>>::store_smi(
            &raw mut (*this).column_offset,
            this as *mut HeapObject,
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    /// [type]: the script type.
    #[inline]
    pub unsafe fn type_(this: *const Self) -> ScriptType {
        ScriptType::from_raw((*this).script_type.load_smi().value())
    }

    #[inline]
    pub unsafe fn set_type(this: *mut Self, value: ScriptType) {
        <TaggedMember<Smi>>::store_smi(
            &raw mut (*this).script_type,
            this as *mut HeapObject,
            Smi::from_int(value as i32),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    /// [line_ends]: FixedArray of line ends positions.
    #[inline]
    pub unsafe fn line_ends(this: *const Self) -> TaggedUnion<Union<Smi, FixedArray>, TaggedObject> {
        (*this).line_ends.load_3()
    }

    #[inline]
    pub unsafe fn set_line_ends(
        this: *mut Self,
        value: TaggedUnion<Union<Smi, FixedArray>, TaggedObject>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union<Smi, FixedArray>>>::store_heap_object_ptr_2(
            &raw mut (*this).line_ends,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    /// [id]: the script id.
    #[inline]
    pub unsafe fn id(this: *const Self) -> i32 { (*this).id.load_smi().value() }

    #[inline]
    pub unsafe fn set_id(this: *mut Self, value: i32) {
        <TaggedMember<Smi>>::store_smi(
            &raw mut (*this).id,
            this as *mut HeapObject,
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn eval_from_shared_or_wrapped_arguments(
        this: *const Self,
    ) -> TaggedUnion<Union3<FixedArray, SharedFunctionInfo, Undefined>> {
        (*this).eval_from_shared_or_wrapped_arguments.load_2()
    }

    #[inline]
    pub unsafe fn set_eval_from_shared_or_wrapped_arguments(
        this: *mut Self,
        value: TaggedUnion<Union3<FixedArray, SharedFunctionInfo, Undefined>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union3<FixedArray, SharedFunctionInfo, Undefined>>>::store_heap_object_ptr(
            &raw mut (*this).eval_from_shared_or_wrapped_arguments,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    /// [wasm_breakpoint_infos]: the list of {BreakPointInfo} objects describing
    /// all WebAssembly breakpoints for modules/instances managed via this script.
    /// This must only be called if the type of this script is TYPE_WASM.
    #[inline]
    pub unsafe fn wasm_breakpoint_infos(this: *const Self) -> Tagged<FixedArray> {
        cast::<
            TaggedUnion<Union3<FixedArray, SharedFunctionInfo, Undefined>>,
            Tagged<FixedArray>,
            FixedArray,
            Union3<FixedArray, SharedFunctionInfo, Undefined>,
        >(Self::eval_from_shared_or_wrapped_arguments(this))
    }

    #[inline]
    pub unsafe fn set_wasm_breakpoint_infos(this: *mut Self, value: Tagged<FixedArray>, mode: WriteBarrierMode) {
        Self::set_eval_from_shared_or_wrapped_arguments(
            this,
            <TaggedUnion<Union3<FixedArray, SharedFunctionInfo, Undefined>>>::from_tagged::<FixedArray>(value),
            mode,
        );
    }

    /// [wasm_native_module]: the wasm {NativeModule} this script belongs to.
    /// This must only be called if the type of this script is TYPE_WASM.
    #[inline]
    pub unsafe fn wasm_managed_native_module(this: *const Self) -> TaggedObject {
        (*this).eval_from_position.load_3().base
    }

    /// [wasm_weak_instance_list]: the list of all {WasmInstanceObject} being
    /// affected by breakpoints that are managed via this script.
    /// This must only be called if the type of this script is TYPE_WASM.
    #[inline]
    pub unsafe fn wasm_weak_instance_list(this: *const Self) -> Tagged<WeakArrayList> {
        cast::<
            TaggedUnion<Union<WeakFixedArray, WeakArrayList>>,
            Tagged<WeakArrayList>,
            WeakArrayList,
            Union<WeakFixedArray, WeakArrayList>,
        >((*this).infos.load_2())
    }

    #[inline]
    pub unsafe fn set_wasm_weak_instance_list(this: *mut Self, value: Tagged<WeakArrayList>, mode: WriteBarrierMode) {
        <TaggedMember<Union<WeakFixedArray, WeakArrayList>>>::store_heap_object_ptr(
            &raw mut (*this).infos,
            this as *mut HeapObject,
            <TaggedUnion<Union<WeakFixedArray, WeakArrayList>>>::from_tagged::<WeakArrayList>(value),
            mode,
        );
    }

    /// Whether the script is implicitly wrapped in a function.
    #[inline]
    pub unsafe fn is_wrapped(this: *const Self) -> bool {
        let is_wrapped = matches!(Self::compilation_kind(this), CompilationKind::Wrapped);
        is_wrapped
    }

    /// Whether the script was compiled via eval (direct or indirect).
    #[inline]
    pub unsafe fn is_eval(this: *const Self) -> bool {
        matches!(Self::compilation_kind(this), CompilationKind::DirectEval)
            || matches!(Self::compilation_kind(this), CompilationKind::IndirectEval)
    }

    /// Whether the script originated from an eval or Function constructor.
    #[inline]
    pub unsafe fn has_eval_origin(this: *const Self) -> bool {
        Self::is_eval(this) || matches!(Self::compilation_kind(this), CompilationKind::FunctionConstructor)
    }

    /// Whether the script is a top-level host script.
    #[inline]
    pub unsafe fn is_host(this: *const Self) -> bool { matches!(Self::compilation_kind(this), CompilationKind::Host) }

    /// [outer_language_mode]: the lexical language mode of the enclosing scope.
    /// Encoded in the 'flags' field.
    #[inline]
    pub unsafe fn outer_language_mode(this: *const Self) -> LanguageMode { Self::flags(this).outer_language_mode() }

    #[inline]
    pub unsafe fn set_outer_language_mode(this: *mut Self, mode: LanguageMode) {
        Self::set_flags(this, Self::flags(this).with_outer_language_mode(mode));
    }

    /// Whether the eval_from_shared field is set with a shared function info
    /// for the eval site.
    #[inline]
    pub unsafe fn has_eval_from_shared(this: *const Self) -> bool {
        is_shared_function_info_heap_object(Self::eval_from_shared_or_wrapped_arguments(this).base)
    }

    #[inline]
    pub unsafe fn set_wrapped_arguments(this: *mut Self, value: Tagged<FixedArray>, mode: WriteBarrierMode) {
        Self::set_eval_from_shared_or_wrapped_arguments(
            this,
            <TaggedUnion<Union3<FixedArray, SharedFunctionInfo, Undefined>>>::from_tagged::<FixedArray>(value),
            mode,
        );
    }

    /// [wrapped_arguments]: for the list of arguments in a wrapped script.
    #[inline]
    pub unsafe fn wrapped_arguments(this: *const Self) -> Tagged<FixedArray> {
        cast::<
            TaggedUnion<Union3<FixedArray, SharedFunctionInfo, Undefined>>,
            Tagged<FixedArray>,
            FixedArray,
            Union3<FixedArray, SharedFunctionInfo, Undefined>,
        >(Self::eval_from_shared_or_wrapped_arguments(this))
    }

    /// [eval_from_position]: the source position in the code for the function
    /// from which eval was called, as positive integer. Or the code offset in the
    /// code from which eval was called, as negative integer.
    #[inline]
    pub unsafe fn eval_from_position(this: *const Self) -> i32 {
        cast::<TaggedUnion<Union<Smi, CppGCManagedBase>, TaggedObject>, TaggedSmi, Smi, Union<Smi, CppGCManagedBase>>(
            (*this).eval_from_position.load_3(),
        )
        .value()
    }

    #[inline]
    pub unsafe fn set_eval_from_position(this: *mut Self, value: i32) {
        <TaggedMember<Union<Smi, CppGCManagedBase>>>::store_heap_object_ptr_2(
            &raw mut (*this).eval_from_position,
            this as *mut HeapObject,
            TaggedUnion::<Union<Smi, CppGCManagedBase>, TaggedObject>::from_tagged_smi(Smi::from_int(value)),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn eval_from_scope_info(this: *const Self) -> TaggedObject {
        TaggedObject::from_tagged_impl((*this).eval_from_scope_info.load_2().base.base)
    }

    #[inline]
    pub unsafe fn has_eval_from_scope_info(this: *const Self) -> bool {
        is_scope_info(Self::eval_from_scope_info(this))
    }

    /// [infos]: weak fixed array containing all shared function infos and scope
    /// infos for eval created from this script.
    #[inline]
    pub unsafe fn infos(this: *const Self) -> Tagged<WeakFixedArray> {
        if matches!(Self::type_(this), ScriptType::Wasm) {
            return <Tagged<WeakFixedArray>>::from_tagged_read_only(get_read_only_roots().empty_weak_fixed_array());
        }
        cast::<
            TaggedUnion<Union<WeakFixedArray, WeakArrayList>>,
            Tagged<WeakFixedArray>,
            WeakFixedArray,
            Union<WeakFixedArray, WeakArrayList>,
        >((*this).infos.load_2())
    }

    #[inline]
    pub unsafe fn set_infos(this: *mut Self, value: Tagged<WeakFixedArray>, mode: WriteBarrierMode) {
        <TaggedMember<Union<WeakFixedArray, WeakArrayList>>>::store_heap_object_ptr(
            &raw mut (*this).infos,
            this as *mut HeapObject,
            <TaggedUnion<Union<WeakFixedArray, WeakArrayList>>>::from_tagged::<WeakFixedArray>(value),
            mode,
        );
    }

    /// [break_on_entry] (wasm only): whether an instrumentation breakpoint is set
    /// for this script; this information will be transferred to existing and
    /// future instances to make sure that we stop before executing any code in
    /// this wasm module.
    #[inline]
    pub unsafe fn break_on_entry(this: *const Self) -> bool { Self::flags(this).break_on_entry() }

    #[inline]
    pub unsafe fn set_break_on_entry(this: *mut Self, value: bool) {
        Self::set_flags(this, Self::flags(this).with_break_on_entry(value));
    }

    /// Read/write the raw 'flags' field. This uses relaxed atomic loads/stores
    /// because the flags are read by background compile threads and updated by the
    /// main thread.
    #[inline]
    pub unsafe fn flags(this: *const Self) -> ScriptFlags {
        // Use a relaxed load since background compile threads read the
        // {compilation_kind()} while the foreground thread might update e.g. the
        // {origin_options}.
        SmiBitFieldMember::<ScriptFlags>::relaxed_load(&raw const (*this).flags)
    }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, new_flags: ScriptFlags) {
        SmiBitFieldMember::<ScriptFlags>::relaxed_store(&raw mut (*this).flags, new_flags);
    }

    /// [compilation_kind]: how the script was compiled (host, direct/indirect
    /// eval, Function constructor, or wrapped). Encoded in the 'flags' field.
    #[inline]
    pub unsafe fn compilation_kind(this: *const Self) -> CompilationKind { Self::flags(this).compilation_kind() }

    #[inline]
    pub unsafe fn set_compilation_kind(this: *mut Self, kind: CompilationKind) {
        Self::set_flags(this, Self::flags(this).with_compilation_kind(kind));
    }

    /// [compilation_state]: determines whether the script has already been
    /// compiled. Encoded in the 'flags' field.
    #[inline]
    pub unsafe fn compilation_state(this: *mut Self) -> ScriptCompilationState { Self::flags(this).compilation_state() }

    #[inline]
    pub unsafe fn set_compilation_state(this: *mut Self, state: ScriptCompilationState) {
        Self::set_flags(this, Self::flags(this).with_compilation_state(state));
    }

    #[inline]
    pub unsafe fn produce_compile_hints(this: *const Self) -> bool { Self::flags(this).produce_compile_hints() }

    #[inline]
    pub unsafe fn set_produce_compile_hints(this: *mut Self, produce_compile_hints: bool) {
        Self::set_flags(this, Self::flags(this).with_produce_compile_hints(produce_compile_hints));
    }

    #[inline]
    pub unsafe fn deserialized(this: *const Self) -> bool { Self::flags(this).deserialized() }

    #[inline]
    pub unsafe fn set_deserialized(this: *mut Self, value: bool) {
        Self::set_flags(this, Self::flags(this).with_deserialized(value));
    }

    /// [is_embedded]: only ever set by the StartupSerializer for user scripts
    /// baked into a snapshot, and intentionally preserved through the code cache.
    /// Encoded in the 'flags' field.
    #[inline]
    pub unsafe fn is_embedded(this: *const Self) -> bool { Self::flags(this).is_embedded() }

    #[inline]
    pub unsafe fn set_is_embedded(this: *mut Self, value: bool) {
        Self::set_flags(this, Self::flags(this).with_is_embedded(value));
    }

    /// [is_repl_mode]: whether this script originated from a REPL via debug
    /// evaluate and therefore has different semantics, e.g. re-declaring let.
    #[inline]
    pub unsafe fn is_repl_mode(this: *const Self) -> bool { Self::flags(this).is_repl_mode() }

    #[inline]
    pub unsafe fn set_is_repl_mode(this: *mut Self, value: bool) {
        Self::set_flags(this, Self::flags(this).with_is_repl_mode(value));
    }

    /// [origin_options]: optional attributes set by the embedder via ScriptOrigin,
    /// and used by the embedder to make decisions about the script. V8 just passes
    /// this through. Encoded in the 'flags' field.
    #[inline]
    pub unsafe fn origin_options(this: *mut Self) -> ScriptOriginOptions {
        ScriptOriginOptions::new(Self::flags(this).origin_options())
    }

    #[inline]
    pub unsafe fn set_origin_options(this: *mut Self, origin_options: ScriptOriginOptions) {
        Self::set_flags(this, Self::flags(this).with_origin_options(origin_options.flags()));
    }

    #[inline]
    pub unsafe fn compiled_lazy_function_positions(this: *const Self) -> TaggedUnion<Union<ArrayList, Undefined>> {
        (*this).compiled_lazy_function_positions.load_2()
    }

    #[inline]
    pub unsafe fn set_compiled_lazy_function_positions(
        this: *mut Self,
        value: TaggedUnion<Union<ArrayList, Undefined>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union<ArrayList, Undefined>>>::store_heap_object_ptr(
            &raw mut (*this).compiled_lazy_function_positions,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn source_url(this: *const Self) -> TaggedUnion<Union<String, Undefined>> { (*this).source_url.load_2() }

    #[inline]
    pub unsafe fn set_source_url(
        this: *mut Self,
        value: TaggedUnion<Union<String, Undefined>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union<String, Undefined>>>::store_heap_object_ptr(
            &raw mut (*this).source_url,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn source_mapping_url(this: *const Self) -> TaggedObject { (*this).source_mapping_url.load_object() }

    #[inline]
    pub unsafe fn set_source_mapping_url(this: *mut Self, value: TaggedObject, mode: WriteBarrierMode) {
        <TaggedMember<Object>>::store_object(&raw mut (*this).source_mapping_url, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn debug_id(this: *const Self) -> TaggedUnion<Union<String, Undefined>> { (*this).debug_id.load_2() }

    #[inline]
    pub unsafe fn set_debug_id(this: *mut Self, value: TaggedUnion<Union<String, Undefined>>, mode: WriteBarrierMode) {
        <TaggedMember<Union<String, Undefined>>>::store_heap_object_ptr(
            &raw mut (*this).debug_id,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn host_defined_options(this: *const Self) -> Tagged<FixedArray> { (*this).host_defined_options.load() }

    #[inline]
    pub unsafe fn set_host_defined_options(this: *mut Self, value: Tagged<FixedArray>, mode: WriteBarrierMode) {
        <TaggedMember<FixedArray>>::store(&raw mut (*this).host_defined_options, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn source_hash(this: *const Self) -> TaggedUnion<Union<String, Undefined>> {
        (*this).source_hash.load_2()
    }

    #[inline]
    pub unsafe fn set_source_hash(
        this: *mut Self,
        value: TaggedUnion<Union<String, Undefined>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union<String, Undefined>>>::store_heap_object_ptr(
            &raw mut (*this).source_hash,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn has_line_ends(this: *const Self) -> bool { Self::line_ends(this).base.base.ne(Smi::zero().base) }

    /// Initialize line_ends array with source code positions of line ends if
    /// it doesn't exist yet.
    #[inline]
    pub unsafe fn init_line_ends(isolate: *mut Isolate, script: DirectHandle<Self>) {
        if Self::has_line_ends(script.arrow().arrow().arrow()) {
            return;
        }
        Self::init_line_ends_internal_isolate(isolate, script);
    }

    pub unsafe fn set_wasm_managed_native_module(this: *mut Self, value: TaggedObject, mode: WriteBarrierMode) {
        <TaggedMember<Union<Smi, CppGCManagedBase>>>::store_heap_object_ptr_2(
            &raw mut (*this).eval_from_position,
            this as *mut HeapObject,
            cast::<
                TaggedObject,
                TaggedUnion<Union<Smi, CppGCManagedBase>, TaggedObject>,
                Union<Smi, CppGCManagedBase>,
                Object,
            >(value),
            mode,
        );
    }

    pub unsafe fn wasm_native_module(this: *const Self) -> CppGCManagedPtr<NativeModule> {
        CppGCManaged::<NativeModule>::ptr::<{ TypeIdForManaged::<NativeModule>::VALUE as u32 }>(
            cast::<TaggedObject, Tagged<CppGCManaged<NativeModule>>, CppGCManaged<NativeModule>, Object>(
                Self::wasm_managed_native_module(this),
            )
            .arrow(),
        )
    }

    pub unsafe fn has_wasm_breakpoint_infos(this: *const Self) -> bool {
        matches!(Self::type_(this), ScriptType::Wasm)
            && *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
                Self::wasm_breakpoint_infos(this).arrow() as *const FixedArrayBase
            )) > 0
    }

    pub unsafe fn set_eval_from_scope_info(this: *mut Self, value: TaggedObject, mode: WriteBarrierMode) {
        <TaggedMember<Union<ScopeInfo, Undefined>>>::store_heap_object_ptr(
            &raw mut (*this).eval_from_scope_info,
            this as *mut HeapObject,
            cast::<TaggedObject, TaggedUnion<Union<ScopeInfo, Undefined>>, Union<ScopeInfo, Undefined>, Object>(value),
            mode,
        );
    }

    /// If script source is an external string, check that the underlying
    /// resource is accessible. Otherwise, always return true.
    pub unsafe fn has_valid_source(this: *mut Self) -> bool {
        let src = TaggedObject::from_tagged_impl(Self::source(this).base.base);
        if !is_string(src) {
            return true;
        }
        let src_str = cast::<TaggedObject, Tagged<String>, String, Object>(src);
        if !StringShape::new(src_str).is_external() {
            return true;
        }
        if String::is_one_byte_representation(src_str.arrow()) {
            return !ExternalOneByteString::resource(
                cast::<TaggedObject, Tagged<ExternalOneByteString>, ExternalOneByteString, Object>(src).arrow(),
            )
            .is_null();
        } else if String::is_two_byte_representation(src_str.arrow()) {
            return !ExternalTwoByteString::resource(
                cast::<TaggedObject, Tagged<ExternalTwoByteString>, ExternalTwoByteString, Object>(src).arrow(),
            )
            .is_null();
        }
        true
    }

    /// If the script has a non-empty sourceURL comment.
    pub unsafe fn has_source_url_comment(this: *const Self) -> bool {
        is_string_heap_object(Self::source_url(this).base)
            && String::length(
                cast::<TaggedUnion<Union<String, Undefined>>, Tagged<String>, String, Union<String, Undefined>>(
                    Self::source_url(this),
                )
                .arrow(),
            ) != 0
    }

    /// If the script has a non-empty sourceMappingURL comment.
    pub unsafe fn has_source_mapping_url_comment(this: *const Self) -> bool {
        is_string(Self::source_mapping_url(this))
            && String::length(
                cast::<TaggedObject, Tagged<String>, String, Object>(Self::source_mapping_url(this)).arrow(),
            ) != 0
    }

    /// Streaming compilation only attaches the source to the Script upon
    /// finalization. This predicate returns true, if this script may still be
    /// unfinalized.
    pub unsafe fn is_maybe_unfinalized(this: *const Self, isolate: *mut Isolate) -> bool {
        // TODO(v8:12051): A more robust detection, e.g. with a dedicated sentinel
        // value.
        is_undefined(Self::source(this).base)
            || String::length(
                cast::<TaggedUnion<Union<String, Undefined>>, Tagged<String>, String, Union<String, Undefined>>(
                    Self::source(this),
                )
                .arrow(),
            ) == 0
    }
}

pub unsafe fn to_string(type_: ScriptType) -> *const i8 {
    match type_ {
        ScriptType::Native => c"native".as_ptr(),
        ScriptType::Extension => c"extension".as_ptr(),
        ScriptType::Normal => c"normal".as_ptr(),
        ScriptType::Wasm => c"wasm".as_ptr(),
        ScriptType::Inspector => c"inspector".as_ptr(),
    }
}

pub unsafe fn to_string_compilation_state(type_: ScriptCompilationState) -> *const i8 {
    match type_ {
        ScriptCompilationState::Initial => c"initial".as_ptr(),
        ScriptCompilationState::Compiled => c"compiled".as_ptr(),
    }
}

pub unsafe fn to_string_compilation_kind(type_: CompilationKind) -> *const i8 {
    match type_ {
        CompilationKind::Host => c"host".as_ptr(),
        CompilationKind::DirectEval => c"direct-eval".as_ptr(),
        CompilationKind::IndirectEval => c"indirect-eval".as_ptr(),
        CompilationKind::FunctionConstructor => c"function-constructor".as_ptr(),
        CompilationKind::Wrapped => c"wrapped".as_ptr(),
    }
}

impl Script {
    /// Look through the list of existing shared function infos to find one
    /// that matches the function literal. Return empty handle if not found.
    pub unsafe fn find_shared_function_info<IsolateT: Copy>(
        script: DirectHandle<Self>,
        isolate: *mut IsolateT,
        function_literal: *mut FunctionLiteral,
    ) -> MaybeHandle<SharedFunctionInfo>
    where
        Handle<SharedFunctionInfo>: handles::New<Tagged<SharedFunctionInfo>, *mut IsolateT>,
    {
        let function_literal_id = FunctionLiteral::function_literal_id(function_literal);
        check_ge!(function_literal_id, 0, c"function_literal_id >= 0");
        // If this check fails, the problem is most probably the function id
        // renumbering done by AstFunctionLiteralIdReindexer; in particular, that
        // AstTraversalVisitor doesn't recurse properly in the construct which
        // triggers the mismatch.
        check_lt_2!(
            function_literal_id as u32,
            *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
                Self::infos(script.arrow().arrow().arrow()).arrow() as *const FixedArrayBase
            )),
            c"static_cast<uint32_t>(function_literal_id) < script->infos()->ulength().value()"
        );
        let shared = <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get_with_acquire_load_tag::<
            TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        >(
            Self::infos(script.arrow().arrow().arrow()).arrow() as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
            function_literal_id as u32,
            ACQUIRE_LOAD,
        );
        let mut heap_object = TaggedHeapObject::new();
        if !shared.base.get_heap_object_with_result_weak(&raw mut heap_object) || is_undefined(heap_object) {
            return MaybeHandle::new();
        }
        let result = <Handle<SharedFunctionInfo> as handles::New<Tagged<SharedFunctionInfo>, *mut IsolateT>>::new(
            cast::<TaggedHeapObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, HeapObject>(heap_object),
            isolate,
        );
        check!(
            is_2::<SharedFunctionInfo, TaggedHeapObject, SharedFunctionInfo, CastTraitsSharedFunctionInfo, ()>(
                result.deref()
            ),
            c"Is<SharedFunctionInfo>(*result)"
        );
        check_eq!(
            SharedFunctionInfo::start_position(result.arrow().arrow()),
            FunctionLiteral::start_position(function_literal),
            c"result->StartPosition() == function_literal->start_position()"
        );
        check_eq!(
            SharedFunctionInfo::end_position(result.arrow().arrow()),
            FunctionLiteral::end_position(function_literal),
            c"result->EndPosition() == function_literal->end_position()"
        );
        check_eq!(
            SharedFunctionInfo::function_literal_id(result.arrow().arrow(), RELAXED_LOAD),
            FunctionLiteral::function_literal_id(function_literal),
            c"result->function_literal_id(kRelaxedLoad) == function_literal->function_literal_id()"
        );
        let _cmp = cmp_eq_impl_function_syntax_kind(
            SharedFunctionInfo::syntax_kind(result.arrow().arrow()),
            FunctionLiteral::syntax_kind(function_literal),
        );
        rt::check!(_cmp, v8_fatal, c"result->syntax_kind() == function_literal->syntax_kind()");
        let _cmp = cmp_eq_impl_function_kind(
            SharedFunctionInfo::kind(result.arrow().arrow()),
            FunctionLiteral::kind(function_literal),
        );
        rt::check!(_cmp, v8_fatal, c"result->kind() == function_literal->kind()");
        FunctionLiteral::set_shared_function_info(function_literal, result);
        MaybeHandle::from_handle::<SharedFunctionInfo>(result)
    }
}

impl ScriptIterator {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        *(*this).iterator() = WeakArrayListIterator::new(Heap::script_list(Isolate::heap_mut(isolate)));
    }

    pub unsafe fn next(this: *mut Self) -> Tagged<Script> {
        let o = TaggedObject::from_tagged_impl(WeakArrayListIterator::next((*this).iterator()).base);
        if o.base.ne(TaggedObject::new().base) {
            return cast::<TaggedObject, Tagged<Script>, Script, Object>(o);
        }
        <Tagged<Script>>::new()
    }
}

impl Script {
    /// Retrieve source position from where eval was called.
    pub unsafe fn get_eval_position(isolate: *mut Isolate, script: DirectHandle<Self>) -> i32 {
        let mut position = Self::eval_from_position(script.arrow().arrow().arrow());
        if position < 0 {
            // Due to laziness, the position may not have been translated from code
            // offset yet, which would be encoded as negative integer. In that case,
            // translate and set the position.
            if !Self::has_eval_from_shared(script.arrow().arrow().arrow()) {
                position = 0;
            } else {
                let shared = DirectHandle::<SharedFunctionInfo>::with_object(
                    Self::eval_from_shared(script.arrow().arrow().arrow()),
                    isolate,
                );
                SharedFunctionInfo::ensure_source_positions_available(isolate, shared);
                position = AbstractCode::source_position(
                    SharedFunctionInfo::abstract_code(shared.arrow().arrow().arrow(), isolate).arrow(),
                    isolate,
                    position.wrapping_neg(),
                );
            }
            Self::set_eval_from_position(script.arrow().arrow().arrow(), position);
        }
        position
    }

    pub unsafe fn set_eval_from_shared(this: *mut Self, shared: Tagged<SharedFunctionInfo>, mode: WriteBarrierMode) {
        Self::set_eval_from_shared_or_wrapped_arguments(
            this,
            <TaggedUnion<Union3<FixedArray, SharedFunctionInfo, Undefined>>>::from_tagged::<SharedFunctionInfo>(shared),
            mode,
        );
    }

    pub unsafe fn eval_from_shared(this: *const Self) -> Tagged<SharedFunctionInfo> {
        cast::<
            TaggedUnion<Union3<FixedArray, SharedFunctionInfo, Undefined>>,
            Tagged<SharedFunctionInfo>,
            SharedFunctionInfo,
            Union3<FixedArray, SharedFunctionInfo, Undefined>,
        >(Self::eval_from_shared_or_wrapped_arguments(this))
    }

    pub unsafe fn get_eval_origin(this: *mut Self) -> Tagged<Self> {
        let mut origin_script = <Tagged<Self>>::from_ptr(this);
        while Self::has_eval_from_shared(origin_script.arrow()) {
            let maybe_script = SharedFunctionInfo::script(Self::eval_from_shared(origin_script.arrow()).arrow());
            check!(is_script_heap_object(maybe_script), c"IsScript(maybe_script)");
            origin_script = cast::<TaggedHeapObject, Tagged<Self>, Self, HeapObject>(maybe_script);
        }
        origin_script
    }

    pub unsafe fn get_line_ends(
        ret: *mut SmallVector<i32, 32>,
        this: *const Self,
        no_gc: *const DisallowGarbageCollection,
    ) {
        let src_obj = TaggedObject::from_tagged_impl(Self::source(this).base.base);
        if is_string(src_obj) {
            String::calculate_line_ends_vector_string(
                ret,
                cast::<TaggedObject, Tagged<String>, String, Object>(src_obj),
                true,
                no_gc,
            );
            return;
        }
        *ret = rt::zeroed!(SmallVector<i32, 32>);
        <SmallVector<i32, 32>>::construct::<{ INLINE_SIZE_32 }>(ret);
    }

    pub unsafe fn init_line_ends_internal_isolate(isolate: *mut Isolate, script: DirectHandle<Self>) {
        let src_obj = TaggedObject::from_tagged_impl(Self::source(script.arrow().arrow().arrow()).base.base);
        if !is_string(src_obj) {
            Self::set_line_ends(
                script.arrow().arrow().arrow(),
                TaggedUnion::<Union<Smi, FixedArray>, TaggedObject>::from_tagged_read_only::<FixedArray>(
                    ReadOnlyRoots::from_isolate(isolate).empty_fixed_array(),
                ),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        } else {
            let src = DirectHandle::<String>::with_object(
                cast::<TaggedObject, Tagged<String>, String, Object>(src_obj),
                isolate,
            );
            let array = DirectHandle::<FixedArray>::from_handle(String::calculate_line_ends::<Isolate, Factory>(
                isolate, src, true,
            ));
            Self::set_line_ends(
                script.arrow().arrow().arrow(),
                TaggedUnion::<Union<Smi, FixedArray>, TaggedObject>::from_tagged::<FixedArray>(array.deref()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
    }

    pub unsafe fn init_line_ends_internal_local_isolate(isolate: *mut LocalIsolate, script: DirectHandle<Self>) {
        let src_obj = TaggedObject::from_tagged_impl(Self::source(script.arrow().arrow().arrow()).base.base);
        if !is_string(src_obj) {
            Self::set_line_ends(
                script.arrow().arrow().arrow(),
                TaggedUnion::<Union<Smi, FixedArray>, TaggedObject>::from_tagged_read_only::<FixedArray>(
                    ReadOnlyRoots::from_local_isolate(isolate).empty_fixed_array(),
                ),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        } else {
            let src = DirectHandle::<String>::with_object_local_isolate::<Tagged<String>>(
                cast::<TaggedObject, Tagged<String>, String, Object>(src_obj),
                isolate,
            );
            let array = DirectHandle::<FixedArray>::from_handle(String::calculate_line_ends::<
                LocalIsolate,
                LocalFactory,
            >(isolate, src, true));
            Self::set_line_ends(
                script.arrow().arrow().arrow(),
                TaggedUnion::<Union<Smi, FixedArray>, TaggedObject>::from_tagged::<FixedArray>(array.deref()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
    }

    /// Will initialize the line ends if required.
    pub unsafe fn set_source_isolate(isolate: *mut Isolate, script: DirectHandle<Self>, source: DirectHandle<String>) {
        Self::set_source(
            script.arrow().arrow().arrow(),
            <TaggedUnion<Union<String, Undefined>>>::from_tagged::<String>(source.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        if Isolate::needs_source_positions(isolate) {
            Self::init_line_ends(isolate, script);
        } else if Self::line_ends(script.arrow().arrow().arrow()).base.base.eq(ReadOnlyRoots::from_isolate(isolate)
            .empty_fixed_array()
            .base
            .base
            .base)
        {
            Self::set_line_ends(
                script.arrow().arrow().arrow(),
                TaggedUnion::<Union<Smi, FixedArray>, TaggedObject>::from_tagged_smi(Smi::zero()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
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
        info: *mut ScriptPositionInfo,
        offset_flag: OffsetFlag,
    ) -> bool {
        Self::init_line_ends(Isolate::Current(), script);
        Self::get_position_info(script.arrow().arrow().arrow(), position, info, offset_flag)
    }

    /// Tells whether this script should be subject to debugging, e.g. for
    /// - scope inspection
    /// - internal break points
    /// - coverage and type profile
    /// - error stack trace
    pub unsafe fn is_subject_to_debugging(this: *const Self) -> bool {
        match Self::type_(this) {
            ScriptType::Normal | ScriptType::Wasm => true,
            ScriptType::Native | ScriptType::Inspector | ScriptType::Extension => false,
        }
    }

    pub unsafe fn is_user_java_script(this: *const Self) -> bool { matches!(Self::type_(this), ScriptType::Normal) }

    pub unsafe fn trace_script_rundown(this: *mut Self) {
        let isolate = Isolate::Current();
        let context_value =
            Context::debug_context_id(Isolate::native_context(isolate).arrow().arrow() as *const Context).base;
        let context_id: i32 = if HeapObject::is_smi_object(context_value) { Smi::to_int(context_value) } else { 0 };
        rt::scoped!(unique_ptr<TracedValue, default_delete<TracedValue>>, value = TracedValue::create());
        TracedValue::set_integer(value.arrow(), c"scriptId".as_ptr(), Self::id(this));
        TracedValue::set_integer(value.arrow(), c"executionContextId".as_ptr(), context_id);
        {
            rt::temp!(t, string);
            TracedValue::set_string(value.arrow(), c"isolate".as_ptr(), {
                to_string_usize(t.p(), Debug::isolate_id(Isolate::debug(isolate)));
                t.live()
            });
        }
        TracedValue::set_boolean(value.arrow(), c"isModule".as_ptr(), Self::origin_options(this).is_module());
        TracedValue::set_boolean(value.arrow(), c"hasSourceUrl".as_ptr(), Self::has_source_url_comment(this));
        if Self::has_valid_source(this) {
            if Self::has_source_url_comment(this) {
                TracedValue::set_string_str(
                    value.arrow(),
                    c"sourceUrl".as_ptr(),
                    rt::scoped(
                        String::to_c_string(
                            cast::<
                                TaggedUnion<Union<String, Undefined>>,
                                Tagged<String>,
                                String,
                                Union<String, Undefined>,
                            >(Self::source_url(this))
                            .arrow(),
                            std::ptr::null_mut::<usize>(),
                        ),
                    )
                    .0
                    .get(),
                );
            }
            if Self::has_source_mapping_url_comment(this) {
                let source_map_url =
                    cast::<TaggedObject, Tagged<String>, String, Object>(Self::source_mapping_url(this));
                // Source maps can be huge. Don't ever put a huge data url source map in
                // the trace. Also omit unusually large regular URLs.
                let max_source_map_url_length: i32 = 2048;
                if String::length(source_map_url.arrow()) > max_source_map_url_length as u32 {
                    // Signal that there is a source map - clients may wish to request it by
                    // other means (such as via CDP) or otherwise warn that a source map was
                    // present but elided.
                    TracedValue::set_boolean(value.arrow(), c"sourceMapUrlElided".as_ptr(), true);
                } else {
                    TracedValue::set_string_str(
                        value.arrow(),
                        c"sourceMapUrl".as_ptr(),
                        rt::scoped(String::to_c_string(source_map_url.arrow(), std::ptr::null_mut::<usize>())).0.get(),
                    );
                }
            }
        }
        if is_string(Self::name(this)) {
            TracedValue::set_string_str(
                value.arrow(),
                c"url".as_ptr(),
                rt::scoped(String::to_c_string(
                    cast::<TaggedObject, Tagged<String>, String, Object>(Self::name(this)).arrow(),
                    std::ptr::null_mut::<usize>(),
                ))
                .0
                .get(),
            );
        }
    }

    pub unsafe fn trace_script_rundown_sources(this: *mut Self) {
        let isolate = Isolate::Current();
        if !is_string_heap_object(Self::source(this).base) {
            return;
        }
        let source = cast::<TaggedUnion<Union<String, Undefined>>, Tagged<String>, String, Union<String, Undefined>>(
            Self::source(this),
        );
        let script_id = Self::id(this);
        let source_length = String::length(source.arrow()) as i32;
        let source_max_length: i32 = 25000000; // 25mb
        let split_max_length: i32 = 1000000; // 1mb
        if source_length > source_max_length {
            rt::scoped!(unique_ptr<TracedValue, default_delete<TracedValue>>, value = TracedValue::create());
            {
                rt::temp!(t, string);
                TracedValue::set_string(value.arrow(), c"isolate".as_ptr(), {
                    to_string_usize(t.p(), Debug::isolate_id(Isolate::debug(isolate)));
                    t.live()
                });
            }
            TracedValue::set_integer(value.arrow(), c"scriptId".as_ptr(), script_id);
            TracedValue::set_integer(value.arrow(), c"length".as_ptr(), source_length);
            TracedValue::set_integer(value.arrow(), c"limit".as_ptr(), source_max_length);
        } else if source_length <= split_max_length {
            rt::scoped!(unique_ptr<TracedValue, default_delete<TracedValue>>, value = TracedValue::create());
            {
                rt::temp!(t, string);
                TracedValue::set_string(value.arrow(), c"isolate".as_ptr(), {
                    to_string_usize(t.p(), Debug::isolate_id(Isolate::debug(isolate)));
                    t.live()
                });
            }
            TracedValue::set_integer(value.arrow(), c"scriptId".as_ptr(), script_id);
            TracedValue::set_integer(value.arrow(), c"length".as_ptr(), source_length);
            TracedValue::set_string_str(
                value.arrow(),
                c"sourceText".as_ptr(),
                rt::scoped(String::to_c_string(source.arrow(), std::ptr::null_mut::<usize>())).0.get(),
            );
        } else {
            let split_count = source_length / split_max_length + 1;
            for i in 0..split_count {
                let begin = i * split_max_length;
                let length = split_max_length.min(source_length - begin);
                rt::scoped!(unique_ptr<TracedValue, default_delete<TracedValue>>, split_trace_value = TracedValue::create());
                TracedValue::set_integer(split_trace_value.arrow(), c"splitIndex".as_ptr(), i);
                TracedValue::set_integer(split_trace_value.arrow(), c"splitCount".as_ptr(), split_count);
                {
                    rt::temp!(t, string);
                    TracedValue::set_string(split_trace_value.arrow(), c"isolate".as_ptr(), {
                        to_string_usize(t.p(), Debug::isolate_id(Isolate::debug(isolate)));
                        t.live()
                    });
                }
                TracedValue::set_integer(split_trace_value.arrow(), c"scriptId".as_ptr(), script_id);
                TracedValue::set_string_str(
                    split_trace_value.arrow(),
                    c"sourceText".as_ptr(),
                    rt::scoped(String::to_c_string_u32(
                        source.arrow(),
                        begin as u32,
                        length as u32,
                        std::ptr::null_mut::<usize>(),
                    ))
                    .0
                    .get(),
                );
            }
        }
    }

    pub unsafe fn add_position_info_offset(this: *const Self, info: *mut ScriptPositionInfo, offset_flag: OffsetFlag) {
        // Add offsets if requested.
        if matches!(offset_flag, OffsetFlag::WithOffset) {
            if (*info).line == 0 {
                (*info).column = (*info).column.wrapping_add(Self::column_offset(this));
            }
            (*info).line = (*info).line.wrapping_add(Self::line_offset(this));
        }
    }
}

pub unsafe fn get_position_info_slow_impl<Char: Copy>(
    source: ConstVector<Char>,
    mut position: i32,
    info: *mut ScriptPositionInfo,
) -> bool
where
    FindGenericClosure<*const Char, i8>: CallWithArgsAndArgs<Char, bool, *const Char, (), 0, 0, 0>,
{
    if position < 0 {
        position = 0;
    }
    let mut line: i32 = 0;
    let begin = cbegin::<Char>(source);
    let end = cend::<Char>(source);
    let mut line_begin = begin;
    while line_begin < end {
        let line_end = find::<Char, i8>(line_begin, end, &(b'\n' as i8));
        if position as isize <= rt::ptr_diff(line_end, begin) {
            (*info).line = line;
            (*info).column = rt::ptr_diff(begin.offset(position as isize), line_begin) as i32;
            (*info).line_start = rt::ptr_diff(line_begin, begin) as i32;
            (*info).line_end = rt::ptr_diff(line_end, begin) as i32;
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
    no_gc: *const DisallowGarbageCollection,
    info: *mut ScriptPositionInfo,
) -> bool {
    if !is_string_heap_object(Script::source(script.arrow()).base) {
        return false;
    }
    let source = cast::<TaggedUnion<Union<String, Undefined>>, Tagged<String>, String, Union<String, Undefined>>(
        Script::source(script.arrow()),
    );
    let mut flat = rt::room!(FlatContent);
    String::get_flat_content(&raw mut flat, source.arrow(), no_gc);
    if FlatContent::is_one_byte(&raw const flat) {
        get_position_info_slow_impl::<u8>(FlatContent::to_one_byte_vector(&raw const flat), position, info)
    } else {
        get_position_info_slow_impl::<u16>(FlatContent::to_uc16_vector(&raw const flat), position, info)
    }
}

pub unsafe fn get_line_end(vector: *const SmallVector<i32, 32>, line: i32) -> i32 {
    *<SmallVector<i32, 32>>::index(vector, line as usize)
}

pub unsafe fn get_line_end_fixed_array(array: Tagged<FixedArray>, line: i32) -> i32 {
    Smi::to_int(<TaggedArrayBase<FixedArray, Object>>::get(
        array.arrow() as *const TaggedArrayBase<FixedArray, Object>,
        line as u32,
    ))
}

pub unsafe fn get_length(vector: *const SmallVector<i32, 32>) -> u32 { <SmallVector<i32, 32>>::size(vector) as u32 }

pub unsafe fn get_length_fixed_array(array: Tagged<FixedArray>) -> u32 {
    *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(array.arrow() as *const FixedArrayBase))
}

pub unsafe fn get_line_ends_container_position_info_i32(
    ends: *const SmallVector<i32, 32>,
    mut position: i32,
    info: *mut ScriptPositionInfo,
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
        (*info).line = 0;
        (*info).line_start = 0;
        (*info).column = position;
    } else {
        let mut left: i32 = 0;
        let mut right = (ends_len - 1) as i32;
        while right > 0 {
            let mid = left.wrapping_add(right.wrapping_sub(left) / 2);
            if position > get_line_end(ends, mid) {
                left = mid.wrapping_add(1);
            } else if position <= get_line_end(ends, mid.wrapping_sub(1)) {
                right = mid.wrapping_sub(1);
            } else {
                (*info).line = mid;
                break;
            }
        }
        (*info).line_start = get_line_end(ends, (*info).line.wrapping_sub(1)).wrapping_add(1);
        (*info).column = position.wrapping_sub((*info).line_start);
    }
    true
}

pub unsafe fn get_line_ends_container_position_info_fixed_array(
    ends: *const Tagged<FixedArray>,
    mut position: i32,
    info: *mut ScriptPositionInfo,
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
        (*info).line = 0;
        (*info).line_start = 0;
        (*info).column = position;
    } else {
        let mut left: i32 = 0;
        let mut right = (ends_len - 1) as i32;
        while right > 0 {
            let mid = left.wrapping_add(right.wrapping_sub(left) / 2);
            if position > get_line_end_fixed_array(*ends, mid) {
                left = mid.wrapping_add(1);
            } else if position <= get_line_end_fixed_array(*ends, mid.wrapping_sub(1)) {
                right = mid.wrapping_sub(1);
            } else {
                (*info).line = mid;
                break;
            }
        }
        (*info).line_start = get_line_end_fixed_array(*ends, (*info).line.wrapping_sub(1)).wrapping_add(1);
        (*info).column = position.wrapping_sub((*info).line_start);
    }
    true
}

impl Script {
    pub unsafe fn get_position_info_internal_i32(
        this: *const Self,
        ends: *const SmallVector<i32, 32>,
        position: i32,
        info: *mut ScriptPositionInfo,
        no_gc: *const DisallowGarbageCollection,
    ) -> bool {
        if !get_line_ends_container_position_info_i32(ends, position, info, *no_gc) {
            return false;
        }
        // Line end is position of the linebreak character.
        (*info).line_end = get_line_end(ends, (*info).line);
        if (*info).line_end > 0 {
            let src = cast::<TaggedUnion<Union<String, Undefined>>, Tagged<String>, String, Union<String, Undefined>>(
                Self::source(this),
            );
            if String::length(src.arrow()) >= (*info).line_end as u32
                && String::get(src.arrow(), (*info).line_end.wrapping_sub(1) as u32) == 13
            {
                (*info).line_end = (*info).line_end.wrapping_sub(1);
            }
        }
        true
    }

    pub unsafe fn get_position_info_internal_fixed_array(
        this: *const Self,
        ends: *const Tagged<FixedArray>,
        position: i32,
        info: *mut ScriptPositionInfo,
        no_gc: *const DisallowGarbageCollection,
    ) -> bool {
        if !get_line_ends_container_position_info_fixed_array(ends, position, info, *no_gc) {
            return false;
        }
        // Line end is position of the linebreak character.
        (*info).line_end = get_line_end_fixed_array(*ends, (*info).line);
        if (*info).line_end > 0 {
            let src = cast::<TaggedUnion<Union<String, Undefined>>, Tagged<String>, String, Union<String, Undefined>>(
                Self::source(this),
            );
            if String::length(src.arrow()) >= (*info).line_end as u32
                && String::get(src.arrow(), (*info).line_end.wrapping_sub(1) as u32) == 13
            {
                (*info).line_end = (*info).line_end.wrapping_sub(1);
            }
        }
        true
    }

    pub unsafe fn get_position_info(
        this: *const Self,
        position: i32,
        info: *mut ScriptPositionInfo,
        offset_flag: OffsetFlag,
    ) -> bool {
        let no_gc = DisallowGarbageCollection::new();
        // For wasm, we use the byte offset as the column.
        if matches!(Self::type_(this), ScriptType::Wasm) {
            rt::scoped!(CppGCManagedPtr<NativeModule>, native_module = Self::wasm_native_module(this));
            let module = NativeModule::module(CppGCManagedPtr::<NativeModule>::arrow_mut(&raw mut native_module));
            if vector::<WasmFunction, allocator<WasmFunction>>::empty(&raw const (*module).functions) {
                return false;
            }
            (*info).line = 0;
            (*info).column = position;
            (*info).line_start =
                (*vector::<WasmFunction, allocator<WasmFunction>>::index(&raw const (*module).functions, 0))
                    .code
                    .offset() as i32;
            (*info).line_end = (*vector::<WasmFunction, allocator<WasmFunction>>::back(&raw const (*module).functions))
                .code
                .end_offset() as i32;
            return true;
        }
        if !Self::has_line_ends(this) {
            // Slow mode: we do not have line_ends. We have to iterate through source.
            if !get_position_info_slow(<Tagged<Self>>::from_ptr(this), position, &raw const no_gc, info) {
                return false;
            }
        } else {
            let ends = cast::<
                TaggedUnion<Union<Smi, FixedArray>, TaggedObject>,
                Tagged<FixedArray>,
                FixedArray,
                Union<Smi, FixedArray>,
            >(Self::line_ends(this));
            if !Self::get_position_info_internal_fixed_array(this, &raw const ends, position, info, &raw const no_gc) {
                return false;
            }
        }
        Self::add_position_info_offset(this, info, offset_flag);
        true
    }

    pub unsafe fn get_position_info_with_line_ends(
        this: *const Self,
        position: i32,
        info: *mut ScriptPositionInfo,
        line_ends: *const SmallVector<i32, 32>,
        offset_flag: OffsetFlag,
    ) -> bool {
        let no_gc = DisallowGarbageCollection::new();
        if !Self::get_position_info_internal_i32(this, line_ends, position, info, &raw const no_gc) {
            return false;
        }
        Self::add_position_info_offset(this, info, offset_flag);
        true
    }

    pub unsafe fn get_line_column_with_line_ends(
        position: i32,
        line: *mut i32,
        column: *mut i32,
        line_ends: *const SmallVector<i32, 32>,
    ) -> bool {
        let no_gc = DisallowGarbageCollection::new();
        let mut info = ScriptPositionInfo::new();
        if !get_line_ends_container_position_info_i32(line_ends, position, &raw mut info, no_gc) {
            *line = -1;
            *column = -1;
            return false;
        }
        *line = info.line;
        *column = info.column;
        true
    }

    /// Wrappers for get_position_info
    pub unsafe fn get_column_number_script(script: DirectHandle<Self>, code_pos: i32) -> i32 {
        let mut info = ScriptPositionInfo::new();
        Self::get_position_info_script(script, code_pos, &raw mut info, OffsetFlag::WithOffset);
        info.column
    }

    pub unsafe fn get_column_number(this: *const Self, code_pos: i32) -> i32 {
        let mut info = ScriptPositionInfo::new();
        Self::get_position_info(this, code_pos, &raw mut info, OffsetFlag::WithOffset);
        info.column
    }

    pub unsafe fn get_line_number_script(script: DirectHandle<Self>, code_pos: i32) -> i32 {
        let mut info = ScriptPositionInfo::new();
        Self::get_position_info_script(script, code_pos, &raw mut info, OffsetFlag::WithOffset);
        info.line
    }

    pub unsafe fn get_line_number(this: *const Self, code_pos: i32) -> i32 {
        let mut info = ScriptPositionInfo::new();
        Self::get_position_info(this, code_pos, &raw mut info, OffsetFlag::WithOffset);
        info.line
    }

    pub unsafe fn get_name_or_source_url(this: *mut Self) -> TaggedObject {
        // Keep in sync with ScriptNameOrSourceURL in messages.js.
        if !is_undefined(Self::source_url(this).base) {
            return TaggedObject::from_tagged_impl(Self::source_url(this).base.base);
        }
        Self::name(this)
    }

    pub unsafe fn get_script_hash(
        isolate: *mut Isolate,
        script: DirectHandle<Self>,
        force_for_inspector: bool,
    ) -> DirectHandle<String> {
        if Self::origin_options(script.arrow().arrow().arrow()).is_opaque() && !force_for_inspector {
            return DirectHandle::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ));
        }
        let maybe_source_hash =
            TaggedObject::from_tagged_impl(Self::source_hash(script.arrow().arrow().arrow()).base.base);
        if is_string(maybe_source_hash) {
            let precomputed = DirectHandle::<String>::with_object(
                cast::<TaggedObject, Tagged<String>, String, Object>(maybe_source_hash),
                isolate,
            );
            if String::length(precomputed.arrow().arrow().arrow()) > 0 {
                return precomputed;
            }
        }
        let maybe_script_source =
            TaggedObject::from_tagged_impl(Self::source(script.arrow().arrow().arrow()).base.base);
        if !is_string(maybe_script_source) {
            return DirectHandle::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ));
        }
        let src_text = direct_handle_tagged::<Tagged<String>, String>(
            cast::<TaggedObject, Tagged<String>, String, Object>(maybe_script_source),
            isolate,
        );
        rt::local!(formatted_hash, [i8; SIZE_OF_FORMATTED_SHA256_DIGEST]);
        rt::scoped!(UniquePtrArray_2<[i8; 0], *mut i8>, string_val = String::to_c_string(src_text.arrow().arrow().arrow(), std::ptr::null_mut::<usize>()));
        let len: usize = rt::strlen(string_val.get());
        rt::local!(hash, [u8; SIZE_OF_SHA256_DIGEST]);
        sha256_hash(string_val.get() as *const rt::c_void, len, hash as *mut u8);
        format_bytes_to_hex(
            formatted_hash as *mut i8,
            SIZE_OF_FORMATTED_SHA256_DIGEST,
            hash as *const u8,
            SIZE_OF_SHA256_DIGEST,
        );
        (*formatted_hash)[SIZE_OF_SHA256_DIGEST * 2] = 0;
        let result = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            formatted_hash as *const i8,
            AllocationType::Young,
        ));
        Self::set_source_hash(
            script.arrow().arrow().arrow(),
            <TaggedUnion<Union<String, Undefined>>>::from_tagged::<String>(result.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        result
    }
}
