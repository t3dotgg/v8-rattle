// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/script-inl.h, src/objects/script.cc, src/objects/script.h

use crate::include::v8_message::ScriptOriginOptions;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__iterator::access::{cbegin, cend};
use crate::lib::__vector::vector::vector_WasmFunction;
use crate::lib::string::string;
use crate::opaque::HeapObjectSizeTag;
use crate::src::ast::ast::FunctionLiteral;
use crate::src::base::bit_field::{
    BitField_HourCycle_0_3, BitField_LanguageDisplay_3_1, BitField_bool_10_1, BitField_bool_11_1, BitField_bool_12_1,
    BitField_bool_13_1, BitField_bool_4_1, BitField_bool_9_1, BitField_i32_5_4, base_kShift_148a0, base_kShift_185f4,
    base_kShift_26d4c, base_kShift_2d3a5, base_kShift_59609, base_kShift_6949d, base_kShift_aba77, base_kShift_f0bc7,
};
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_3247d, base_CmpEQImpl_T_T_424_52daf};
use crate::src::base::small_vector::{SmallVector_i32_32, base_kInlineSize_ac348};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::base_Vector_d161b;
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::{LanguageMode, allocation_type, kAcquireLoad, kRelaxedLoad, kRelaxedStore};
use crate::src::copies::base::logging::{CmpGEImpl_i32_i32, CmpLTImpl_u32_u32};
use crate::src::copies::lib::__algorithm::find::{find_const_u16_ptr_i8, find_const_u8_ptr_i8};
use crate::src::debug::debug::Debug;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{DirectHandle, Handle, internal_direct_handle_T_Isolate_ptr_140_6c2a3};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::bit_field_group::BitFieldGroup;
use crate::src::objects::casting::{
    Is_1cb5, internal_Cast_T_SourceLocation_520_16ead, internal_Cast_T_SourceLocation_520_31341,
    internal_Cast_T_SourceLocation_520_7b03b, internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15,
    internal_Cast_Tagged_Object_SourceLocation_520_19179, internal_Cast_Tagged_Object_SourceLocation_520_4a3b5,
    internal_Cast_Tagged_Object_SourceLocation_520_b46eb,
};
use crate::src::objects::contexts::Context;
use crate::src::objects::fixed_array::{
    FixedArray, TaggedArrayBase_FixedArray_Object, TaggedArrayBase_WeakFixedArray_MaybeObject, WeakArrayList,
    WeakArrayList_Iterator_, WeakFixedArray,
};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::{
    AllocationWitness, HeapObject, IsScopeInfo, IsScript_Tagged_HeapObject, IsSharedFunctionInfo_Tagged_HeapObject,
    IsString, IsString_Tagged_HeapObject,
};
use crate::src::objects::managed::{CppGCManaged, CppGCManagedBase, CppGCManaged_Ptr, TypeIdForManaged};
use crate::src::objects::objects::{UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::IsUndefined_Tagged_HeapObject;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{
    ExternalOneByteString, ExternalTwoByteString, InternalizedString, StringShape, String_, String__FlatContent,
};
use crate::src::objects::struct_::Struct;
use crate::src::objects::tagged::{
    Tagged_HeapObject, Tagged_Object, Tagged_Union_ArrayList_Undefined, Tagged_Union_Smi_CppGCManagedBase,
    Tagged_Union_Smi_FixedArray, Tagged_Union_String__Undefined, Tagged_efc8, internal_Tagged_351e1,
    internal_Tagged_c3d49,
};
use crate::src::objects::tagged_field::{
    SmiBitFieldMember, TaggedMember_0049, TaggedMember_0392, TaggedMember_FixedArray, TaggedMember_Object,
    TaggedMember_Smi, TaggedMember_Union_ArrayList_Undefined, TaggedMember_Union_ScopeInfo_Undefined,
    TaggedMember_Union_Smi_CppGCManagedBase, TaggedMember_Union_Smi_FixedArray, TaggedMember_Union_String__Undefined,
};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::{Union_FixedArray_8262, internal_Union_e13b5};
use crate::src::roots::roots::{GetReadOnlyRoots, ReadOnlyRoots};
use crate::src::tracing::traced_value::TracedValue;
use crate::src::utils::hex_format::FormatBytesToHex;
use crate::src::utils::sha_256::{SHA256_hash, kSizeOfFormattedSha256Digest, kSizeOfSha256Digest};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::third_party::libc__::src::src::string::to_string_usize;

impl Script {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        witness: *const AllocationWitness,
        source: Tagged_Union_String__Undefined,
        script_id: i32,
    ) {
        Struct::ctor(this as *mut Struct, AllocationWitness::roots(witness).script_map());
        TaggedMember_Union_String__Undefined::internal_ctor_AllocationWitness_ref_T_e5ded(
            &raw mut (*this).source_,
            witness,
            source,
        );
        TaggedMember_Object::internal_ctor_T_77_39d19::<Undefined>(
            &raw mut (*this).name_,
            AllocationWitness::roots(witness).undefined_value(),
        );
        TaggedMember_Smi::internal_ctor_Tagged_Smi_daa5d(&raw mut (*this).line_offset_, Smi::zero());
        TaggedMember_Smi::internal_ctor_Tagged_Smi_daa5d(&raw mut (*this).column_offset_, Smi::zero());
        TaggedMember_Smi::internal_ctor_Tagged_Smi_daa5d(
            &raw mut (*this).script_type_,
            Smi::internal_FromEnum_T_92_7a213(script_type::kNormal),
        );
        TaggedMember_Union_Smi_FixedArray::internal_ctor_Tagged_Smi_111e7(&raw mut (*this).line_ends_, Smi::zero());
        TaggedMember_Smi::internal_ctor_Tagged_Smi_daa5d(&raw mut (*this).id_, Smi::FromInt(script_id));
        TaggedMember_0049::internal_ctor_T_77_b5e59::<Undefined>(
            &raw mut (*this).eval_from_shared_or_wrapped_arguments_,
            AllocationWitness::roots(witness).undefined_value(),
        );
        TaggedMember_Union_Smi_CppGCManagedBase::internal_ctor_Tagged_Smi_111e7(
            &raw mut (*this).eval_from_position_,
            Smi::zero(),
        );
        TaggedMember_Union_ScopeInfo_Undefined::internal_ctor_T_77_b5e59::<Undefined>(
            &raw mut (*this).eval_from_scope_info_,
            AllocationWitness::roots(witness).undefined_value(),
        );
        TaggedMember_0392::internal_ctor_T_77_b5e59::<WeakFixedArray>(
            &raw mut (*this).infos_,
            AllocationWitness::roots(witness).empty_weak_fixed_array(),
        );
        TaggedMember_Union_ArrayList_Undefined::internal_ctor_T_77_b5e59::<Undefined>(
            &raw mut (*this).compiled_lazy_function_positions_,
            AllocationWitness::roots(witness).undefined_value(),
        );
        SmiBitFieldMember::<Script_Flags>::ctor_RelaxedStoreTag(
            &raw mut (*this).flags_,
            Script_Flags::new(),
            kRelaxedStore,
        );
        TaggedMember_Union_String__Undefined::internal_ctor_T_77_b5e59::<Undefined>(
            &raw mut (*this).source_url_,
            AllocationWitness::roots(witness).undefined_value(),
        );
        TaggedMember_Object::internal_ctor_T_77_39d19::<Undefined>(
            &raw mut (*this).source_mapping_url_,
            AllocationWitness::roots(witness).undefined_value(),
        );
        TaggedMember_Union_String__Undefined::internal_ctor_T_77_b5e59::<Undefined>(
            &raw mut (*this).debug_id_,
            AllocationWitness::roots(witness).undefined_value(),
        );
        TaggedMember_FixedArray::ctor_FixedArray(
            &raw mut (*this).host_defined_options_,
            AllocationWitness::roots(witness).empty_fixed_array(),
        );
        TaggedMember_Union_String__Undefined::internal_ctor_T_77_b5e59::<Undefined>(
            &raw mut (*this).source_hash_,
            AllocationWitness::roots(witness).undefined_value(),
        );
    }

    #[inline]
    pub unsafe fn ctor_Tagged_Script(
        this: *mut Self,
        witness: *const AllocationWitness,
        old_script: internal_Tagged_c3d49<Self, Tagged_HeapObject>,
        source: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        script_id: i32,
    ) {
        Struct::ctor(this as *mut Struct, AllocationWitness::roots(witness).script_map());
        TaggedMember_Union_String__Undefined::internal_ctor_AllocationWitness_ref_T_e5ded(
            &raw mut (*this).source_,
            witness,
            Tagged_Union_String__Undefined::internal_new_T_674_418ab::<String_>(source),
        );
        TaggedMember_Object::ctor_AllocationWitness_ref_Tagged_Object(
            &raw mut (*this).name_,
            witness,
            Self::name(old_script.op_arrow()),
        );
        TaggedMember_Smi::internal_ctor_Tagged_Smi_daa5d(
            &raw mut (*this).line_offset_,
            Smi::FromInt(Self::line_offset(old_script.op_arrow())),
        );
        TaggedMember_Smi::internal_ctor_Tagged_Smi_daa5d(
            &raw mut (*this).column_offset_,
            Smi::FromInt(Self::column_offset(old_script.op_arrow())),
        );
        TaggedMember_Smi::internal_ctor_Tagged_Smi_daa5d(
            &raw mut (*this).script_type_,
            Smi::internal_FromEnum_T_92_7a213(Self::type_(old_script.op_arrow())),
        );
        TaggedMember_Union_Smi_FixedArray::internal_ctor_Tagged_Smi_111e7(&raw mut (*this).line_ends_, Smi::zero());
        TaggedMember_Smi::internal_ctor_Tagged_Smi_daa5d(&raw mut (*this).id_, Smi::FromInt(script_id));
        TaggedMember_0049::internal_ctor_AllocationWitness_ref_T_e5ded(
            &raw mut (*this).eval_from_shared_or_wrapped_arguments_,
            witness,
            Self::eval_from_shared_or_wrapped_arguments(old_script.op_arrow()),
        );
        TaggedMember_Union_Smi_CppGCManagedBase::internal_ctor_Tagged_Smi_111e7(
            &raw mut (*this).eval_from_position_,
            Smi::FromInt(Self::eval_from_position(old_script.op_arrow())),
        );
        TaggedMember_Union_ScopeInfo_Undefined::internal_ctor_AllocationWitness_ref_T_e5ded(
            &raw mut (*this).eval_from_scope_info_,
            witness,
            (*old_script.op_arrow()).eval_from_scope_info_.internal_load_const_f543d(),
        );
        TaggedMember_0392::internal_ctor_T_77_b5e59::<WeakFixedArray>(
            &raw mut (*this).infos_,
            AllocationWitness::roots(witness).empty_weak_fixed_array(),
        );
        TaggedMember_Union_ArrayList_Undefined::internal_ctor_T_77_b5e59::<Undefined>(
            &raw mut (*this).compiled_lazy_function_positions_,
            AllocationWitness::roots(witness).undefined_value(),
        );
        SmiBitFieldMember::<Script_Flags>::ctor_RelaxedStoreTag(
            &raw mut (*this).flags_,
            Self::flags(old_script.op_arrow()),
            kRelaxedStore,
        );
        TaggedMember_Union_String__Undefined::internal_ctor_T_77_b5e59::<Undefined>(
            &raw mut (*this).source_url_,
            AllocationWitness::roots(witness).undefined_value(),
        );
        TaggedMember_Object::internal_ctor_T_77_39d19::<Undefined>(
            &raw mut (*this).source_mapping_url_,
            AllocationWitness::roots(witness).undefined_value(),
        );
        TaggedMember_Union_String__Undefined::internal_ctor_T_77_b5e59::<Undefined>(
            &raw mut (*this).debug_id_,
            AllocationWitness::roots(witness).undefined_value(),
        );
        TaggedMember_FixedArray::internal_ctor_AllocationWitness_ref_T_b078b(
            &raw mut (*this).host_defined_options_,
            witness,
            Self::host_defined_options(old_script.op_arrow()),
        );
        TaggedMember_Union_String__Undefined::internal_ctor_T_77_b5e59::<Undefined>(
            &raw mut (*this).source_hash_,
            AllocationWitness::roots(witness).undefined_value(),
        );
    }

    /// [source]: the script source.
    #[inline]
    pub unsafe fn source(this: *const Self) -> Tagged_Union_String__Undefined {
        (*this).source_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn set_source(this: *mut Self, value: Tagged_Union_String__Undefined, mode: WriteBarrierMode) {
        TaggedMember_Union_String__Undefined::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).source_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    /// [name]: the script name.
    #[inline]
    pub unsafe fn name(this: *const Self) -> Tagged_Object { (*this).name_.internal_load_const_8fdac() }

    #[inline]
    pub unsafe fn set_name(this: *mut Self, value: Tagged_Object, mode: WriteBarrierMode) {
        TaggedMember_Object::store_Tagged_Object(&raw mut (*this).name_, this as *mut HeapObject, value, mode);
    }

    /// [line_offset]: script line offset in resource from where it was extracted.
    #[inline]
    pub unsafe fn line_offset(this: *const Self) -> i32 { (*this).line_offset_.internal_load_const_f32e3().value() }

    #[inline]
    pub unsafe fn set_line_offset(this: *mut Self, value: i32) {
        TaggedMember_Smi::store_Tagged_Smi(
            &raw mut (*this).line_offset_,
            this as *mut HeapObject,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    /// [column_offset]: script column offset in resource from where it was
    /// extracted.
    #[inline]
    pub unsafe fn column_offset(this: *const Self) -> i32 { (*this).column_offset_.internal_load_const_f32e3().value() }

    #[inline]
    pub unsafe fn set_column_offset(this: *mut Self, value: i32) {
        TaggedMember_Smi::store_Tagged_Smi(
            &raw mut (*this).column_offset_,
            this as *mut HeapObject,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    /// [type]: the script type.
    #[inline]
    pub unsafe fn type_(this: *const Self) -> Script_Type { (*this).script_type_.internal_load_const_f32e3().value() }

    #[inline]
    pub unsafe fn set_type(this: *mut Self, value: Script_Type) {
        TaggedMember_Smi::store_Tagged_Smi(
            &raw mut (*this).script_type_,
            this as *mut HeapObject,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    /// [line_ends]: FixedArray of line ends positions.
    #[inline]
    pub unsafe fn line_ends(this: *const Self) -> Tagged_Union_Smi_FixedArray {
        (*this).line_ends_.internal_load_const_8b84d()
    }

    #[inline]
    pub unsafe fn set_line_ends(this: *mut Self, value: Tagged_Union_Smi_FixedArray, mode: WriteBarrierMode) {
        TaggedMember_Union_Smi_FixedArray::internal_store_HeapObject_ptr_T_WriteBarrierMode_98433(
            &raw mut (*this).line_ends_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    /// [id]: the script id.
    #[inline]
    pub unsafe fn id(this: *const Self) -> i32 { (*this).id_.internal_load_const_f32e3().value() }

    #[inline]
    pub unsafe fn set_id(this: *mut Self, value: i32) {
        TaggedMember_Smi::store_Tagged_Smi(
            &raw mut (*this).id_,
            this as *mut HeapObject,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn eval_from_shared_or_wrapped_arguments(
        this: *const Self,
    ) -> internal_Tagged_351e1<Union_FixedArray_8262, Tagged_HeapObject> {
        (*this).eval_from_shared_or_wrapped_arguments_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn set_eval_from_shared_or_wrapped_arguments(
        this: *mut Self,
        value: internal_Tagged_351e1<Union_FixedArray_8262, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_0049::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).eval_from_shared_or_wrapped_arguments_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    /// [wasm_breakpoint_infos]: the list of {BreakPointInfo} objects describing
    /// all WebAssembly breakpoints for modules/instances managed via this script.
    /// This must only be called if the type of this script is TYPE_WASM.
    #[inline]
    pub unsafe fn wasm_breakpoint_infos(this: *const Self) -> internal_Tagged_c3d49<FixedArray, Tagged_HeapObject> {
        internal_Cast_T_SourceLocation_520_31341::<Union_FixedArray_8262, FixedArray>(
            Self::eval_from_shared_or_wrapped_arguments(this),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn set_wasm_breakpoint_infos(
        this: *mut Self,
        value: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        Self::set_eval_from_shared_or_wrapped_arguments(
            this,
            internal_Tagged_351e1::<Union_FixedArray_8262, Tagged_HeapObject>::internal_new_T_674_418ab::<FixedArray>(
                value,
            ),
            mode,
        );
    }

    /// [wasm_native_module]: the wasm {NativeModule} this script belongs to.
    /// This must only be called if the type of this script is TYPE_WASM.
    #[inline]
    pub unsafe fn wasm_managed_native_module(this: *const Self) -> Tagged_Object {
        (*this).eval_from_position_.internal_load_const_8b84d().base
    }

    /// [wasm_weak_instance_list]: the list of all {WasmInstanceObject} being
    /// affected by breakpoints that are managed via this script.
    /// This must only be called if the type of this script is TYPE_WASM.
    #[inline]
    pub unsafe fn wasm_weak_instance_list(
        this: *const Self,
    ) -> internal_Tagged_c3d49<WeakArrayList, Tagged_HeapObject> {
        internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<WeakFixedArray, WeakArrayList>, WeakArrayList>(
            (*this).infos_.internal_load_const_f543d(),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn set_wasm_weak_instance_list(
        this: *mut Self,
        value: internal_Tagged_c3d49<WeakArrayList, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_0392::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).infos_,
            this as *mut HeapObject,
            Tagged_efc8::internal_new_T_674_418ab::<WeakArrayList>(value),
            mode,
        );
    }

    /// Whether the script is implicitly wrapped in a function.
    #[inline]
    pub unsafe fn is_wrapped(this: *const Self) -> bool {
        let is_wrapped = Self::compilation_kind(this) == script_compilation_kind::kWrapped;
        is_wrapped
    }

    /// Whether the script was compiled via eval (direct or indirect).
    #[inline]
    pub unsafe fn is_eval(this: *const Self) -> bool {
        Self::compilation_kind(this) == script_compilation_kind::kDirectEval
            || Self::compilation_kind(this) == script_compilation_kind::kIndirectEval
    }

    /// Whether the script originated from an eval or Function constructor.
    #[inline]
    pub unsafe fn has_eval_origin(this: *const Self) -> bool {
        Self::is_eval(this) || Self::compilation_kind(this) == script_compilation_kind::kFunctionConstructor
    }

    /// Whether the script is a top-level host script.
    #[inline]
    pub unsafe fn is_host(this: *const Self) -> bool { Self::compilation_kind(this) == script_compilation_kind::kHost }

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
        IsSharedFunctionInfo_Tagged_HeapObject(Self::eval_from_shared_or_wrapped_arguments(this).base)
    }

    #[inline]
    pub unsafe fn set_wrapped_arguments(
        this: *mut Self,
        value: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        Self::set_eval_from_shared_or_wrapped_arguments(
            this,
            internal_Tagged_351e1::<Union_FixedArray_8262, Tagged_HeapObject>::internal_new_T_674_418ab::<FixedArray>(
                value,
            ),
            mode,
        );
    }

    /// [wrapped_arguments]: for the list of arguments in a wrapped script.
    #[inline]
    pub unsafe fn wrapped_arguments(this: *const Self) -> internal_Tagged_c3d49<FixedArray, Tagged_HeapObject> {
        internal_Cast_T_SourceLocation_520_31341::<Union_FixedArray_8262, FixedArray>(
            Self::eval_from_shared_or_wrapped_arguments(this),
            SourceLocation::CurrentIfDebug(),
        )
    }

    /// [eval_from_position]: the source position in the code for the function
    /// from which eval was called, as positive integer. Or the code offset in the
    /// code from which eval was called, as negative integer.
    #[inline]
    pub unsafe fn eval_from_position(this: *const Self) -> i32 {
        internal_Cast_T_SourceLocation_520_16ead::<internal_Union_e13b5<Smi, CppGCManagedBase>>(
            (*this).eval_from_position_.internal_load_const_8b84d(),
            SourceLocation::CurrentIfDebug(),
        )
        .value()
    }

    #[inline]
    pub unsafe fn set_eval_from_position(this: *mut Self, value: i32) {
        TaggedMember_Union_Smi_CppGCManagedBase::internal_store_HeapObject_ptr_T_WriteBarrierMode_98433(
            &raw mut (*this).eval_from_position_,
            this as *mut HeapObject,
            Tagged_Union_Smi_CppGCManagedBase::internal_new_Tagged_Smi_674_36c61(Smi::FromInt(value)),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn eval_from_scope_info(this: *const Self) -> Tagged_Object {
        Tagged_Object::new_TaggedImpl_1_usize((*this).eval_from_scope_info_.internal_load_const_f543d().base.base)
    }

    #[inline]
    pub unsafe fn has_eval_from_scope_info(this: *const Self) -> bool { IsScopeInfo(Self::eval_from_scope_info(this)) }

    /// [infos]: weak fixed array containing all shared function infos and scope
    /// infos for eval created from this script.
    #[inline]
    pub unsafe fn infos(this: *const Self) -> internal_Tagged_c3d49<WeakFixedArray, Tagged_HeapObject> {
        if Self::type_(this) == script_type::kWasm {
            return internal_Tagged_c3d49::<WeakFixedArray, Tagged_HeapObject>::internal_new_T_768_ad19d::<
                WeakFixedArray,
            >(GetReadOnlyRoots().empty_weak_fixed_array());
        }
        internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<WeakFixedArray, WeakArrayList>, WeakFixedArray>(
            (*this).infos_.internal_load_const_f543d(),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn set_infos(
        this: *mut Self,
        value: internal_Tagged_c3d49<WeakFixedArray, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_0392::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).infos_,
            this as *mut HeapObject,
            Tagged_efc8::internal_new_T_674_418ab::<WeakFixedArray>(value),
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
    pub unsafe fn flags(this: *const Self) -> Script_Flags {
        // Use a relaxed load since background compile threads read the
        // {compilation_kind()} while the foreground thread might update e.g. the
        // {origin_options}.
        SmiBitFieldMember::<Script_Flags>::internal_Relaxed_Load_const_ed492(&raw const (*this).flags_)
    }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, new_flags: Script_Flags) {
        SmiBitFieldMember::<Script_Flags>::internal_Relaxed_Store_Flags_b40c1(&raw mut (*this).flags_, new_flags);
    }

    /// [compilation_kind]: how the script was compiled (host, direct/indirect
    /// eval, Function constructor, or wrapped). Encoded in the 'flags' field.
    #[inline]
    pub unsafe fn compilation_kind(this: *const Self) -> Script_CompilationKind { Self::flags(this).compilation_kind() }

    #[inline]
    pub unsafe fn set_compilation_kind(this: *mut Self, kind: Script_CompilationKind) {
        Self::set_flags(this, Self::flags(this).with_compilation_kind(kind));
    }

    /// [compilation_state]: determines whether the script has already been
    /// compiled. Encoded in the 'flags' field.
    #[inline]
    pub unsafe fn compilation_state(this: *mut Self) -> Script_CompilationState {
        Self::flags(this).compilation_state()
    }

    #[inline]
    pub unsafe fn set_compilation_state(this: *mut Self, state: Script_CompilationState) {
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
        Self::set_flags(this, Self::flags(this).with_origin_options(origin_options.Flags()));
    }

    #[inline]
    pub unsafe fn compiled_lazy_function_positions(this: *const Self) -> Tagged_Union_ArrayList_Undefined {
        (*this).compiled_lazy_function_positions_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn set_compiled_lazy_function_positions(
        this: *mut Self,
        value: Tagged_Union_ArrayList_Undefined,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Union_ArrayList_Undefined::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).compiled_lazy_function_positions_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn source_url(this: *const Self) -> Tagged_Union_String__Undefined {
        (*this).source_url_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn set_source_url(this: *mut Self, value: Tagged_Union_String__Undefined, mode: WriteBarrierMode) {
        TaggedMember_Union_String__Undefined::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).source_url_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn source_mapping_url(this: *const Self) -> Tagged_Object {
        (*this).source_mapping_url_.internal_load_const_8fdac()
    }

    #[inline]
    pub unsafe fn set_source_mapping_url(this: *mut Self, value: Tagged_Object, mode: WriteBarrierMode) {
        TaggedMember_Object::store_Tagged_Object(
            &raw mut (*this).source_mapping_url_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn debug_id(this: *const Self) -> Tagged_Union_String__Undefined {
        (*this).debug_id_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn set_debug_id(this: *mut Self, value: Tagged_Union_String__Undefined, mode: WriteBarrierMode) {
        TaggedMember_Union_String__Undefined::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).debug_id_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn host_defined_options(this: *const Self) -> internal_Tagged_c3d49<FixedArray, Tagged_HeapObject> {
        (*this).host_defined_options_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_host_defined_options(
        this: *mut Self,
        value: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_FixedArray::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).host_defined_options_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn source_hash(this: *const Self) -> Tagged_Union_String__Undefined {
        (*this).source_hash_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn set_source_hash(this: *mut Self, value: Tagged_Union_String__Undefined, mode: WriteBarrierMode) {
        TaggedMember_Union_String__Undefined::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).source_hash_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn has_line_ends(this: *const Self) -> bool {
        Self::line_ends(this).base.base.op_ne::<1>(Smi::zero().base)
    }

    /// Initialize line_ends array with source code positions of line ends if
    /// it doesn't exist yet.
    #[inline]
    pub unsafe fn InitLineEnds(isolate: *mut Isolate, script: DirectHandle<Self>) {
        if Self::has_line_ends(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            return;
        }
        Self::InitLineEndsInternal_Isolate(isolate, script);
    }

    pub unsafe fn set_wasm_managed_native_module(this: *mut Self, value: Tagged_Object, mode: WriteBarrierMode) {
        TaggedMember_Union_Smi_CppGCManagedBase::internal_store_HeapObject_ptr_T_WriteBarrierMode_98433(
            &raw mut (*this).eval_from_position_,
            this as *mut HeapObject,
            internal_Cast_Tagged_Object_SourceLocation_520_4a3b5::<internal_Union_e13b5<Smi, CppGCManagedBase>>(
                value,
                SourceLocation::CurrentIfDebug(),
            ),
            mode,
        );
    }

    pub unsafe fn wasm_native_module(this: *const Self) -> CppGCManaged_Ptr<NativeModule> {
        CppGCManaged::<NativeModule>::ptr::<{ TypeIdForManaged::<NativeModule>::internal_value_51f52 }>(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<CppGCManaged<NativeModule>>(
                Self::wasm_managed_native_module(this),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
        )
    }

    pub unsafe fn has_wasm_breakpoint_infos(this: *const Self) -> bool {
        Self::type_(this) == script_type::kWasm
            && *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                Self::wasm_breakpoint_infos(this).op_arrow() as *const FixedArrayBase,
            )) > 0
    }

    pub unsafe fn set_eval_from_scope_info(this: *mut Self, value: Tagged_Object, mode: WriteBarrierMode) {
        TaggedMember_Union_ScopeInfo_Undefined::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).eval_from_scope_info_,
            this as *mut HeapObject,
            internal_Cast_Tagged_Object_SourceLocation_520_b46eb::<internal_Union_e13b5<ScopeInfo, Undefined>>(
                value,
                SourceLocation::CurrentIfDebug(),
            ),
            mode,
        );
    }

    /// If script source is an external string, check that the underlying
    /// resource is accessible. Otherwise, always return true.
    pub unsafe fn HasValidSource(this: *mut Self) -> bool {
        let src = Tagged_Object::new_TaggedImpl_1_usize(Self::source(this).base.base);
        if !IsString(src) {
            return true;
        }
        let src_str =
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(src, SourceLocation::CurrentIfDebug());
        if !StringShape::new_Tagged_String_(src_str).IsExternal() {
            return true;
        }
        if String_::IsOneByteRepresentation(src_str.op_arrow()) {
            return !ExternalOneByteString::resource(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<ExternalOneByteString>(
                    src,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            )
            .is_null();
        } else if String_::IsTwoByteRepresentation(src_str.op_arrow()) {
            return !ExternalTwoByteString::resource(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<ExternalTwoByteString>(
                    src,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            )
            .is_null();
        }
        true
    }

    /// If the script has a non-empty sourceURL comment.
    pub unsafe fn HasSourceURLComment(this: *const Self) -> bool {
        IsString_Tagged_HeapObject(Self::source_url(this).base)
            && String_::length(
                internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<String_, Undefined>, String_>(
                    Self::source_url(this),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            ) != 0
    }

    /// If the script has a non-empty sourceMappingURL comment.
    pub unsafe fn HasSourceMappingURLComment(this: *const Self) -> bool {
        IsString(Self::source_mapping_url(this))
            && String_::length(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                    Self::source_mapping_url(this),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            ) != 0
    }

    /// Streaming compilation only attaches the source to the Script upon
    /// finalization. This predicate returns true, if this script may still be
    /// unfinalized.
    pub unsafe fn IsMaybeUnfinalized(this: *const Self, isolate: *mut Isolate) -> bool {
        // TODO(v8:12051): A more robust detection, e.g. with a dedicated sentinel
        // value.
        IsUndefined_Tagged_HeapObject(Self::source(this).base)
            || String_::length(
                internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<String_, Undefined>, String_>(
                    Self::source(this),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            ) == 0
    }
}

pub unsafe fn ToString(type_: Script_Type) -> *const i8 {
    match type_ {
        script_type::kNative => return c"native".as_ptr(),
        script_type::kExtension => return c"extension".as_ptr(),
        script_type::kNormal => return c"normal".as_ptr(),
        script_type::kWasm => return c"wasm".as_ptr(),
        script_type::kInspector => return c"inspector".as_ptr(),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn ToString_CompilationState(type_: Script_CompilationState) -> *const i8 {
    match type_ {
        script_compilation_state::kInitial => return c"initial".as_ptr(),
        script_compilation_state::kCompiled => return c"compiled".as_ptr(),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn ToString_CompilationKind(type_: Script_CompilationKind) -> *const i8 {
    match type_ {
        script_compilation_kind::kHost => return c"host".as_ptr(),
        script_compilation_kind::kDirectEval => return c"direct-eval".as_ptr(),
        script_compilation_kind::kIndirectEval => return c"indirect-eval".as_ptr(),
        script_compilation_kind::kFunctionConstructor => return c"function-constructor".as_ptr(),
        script_compilation_kind::kWrapped => return c"wrapped".as_ptr(),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

impl Script {
    /// Look through the list of existing shared function infos to find one
    /// that matches the function literal. Return empty handle if not found.
    pub unsafe fn FindSharedFunctionInfo_Isolate(
        script: DirectHandle<Self>,
        isolate: *mut Isolate,
        function_literal: *mut FunctionLiteral,
    ) -> MaybeHandle<SharedFunctionInfo> {
        let function_literal_id = FunctionLiteral::function_literal_id(function_literal);
        let _cmp = CmpGEImpl_i32_i32(function_literal_id, 0);
        rt::check!(_cmp, V8_Fatal, c"function_literal_id >= 0");
        // If this check fails, the problem is most probably the function id
        // renumbering done by AstFunctionLiteralIdReindexer; in particular, that
        // AstTraversalVisitor doesn't recurse properly in the construct which
        // triggers the mismatch.
        let _cmp = CmpLTImpl_u32_u32(
            function_literal_id as u32,
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                Self::infos(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow()
                    as *const FixedArrayBase,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"static_cast<uint32_t>(function_literal_id) < script->infos()->ulength().value()");
        let shared = TaggedArrayBase_WeakFixedArray_MaybeObject::internal_get_u32_AcquireLoadTag_const_546b8(
            Self::infos(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow()
                as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
            function_literal_id as u32,
            kAcquireLoad,
        );
        let mut heap_object = Tagged_HeapObject::new();
        if !shared
            .base
            .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
                &raw mut heap_object,
            )
            || IsUndefined_Tagged_HeapObject(heap_object)
        {
            return MaybeHandle::<SharedFunctionInfo>::new();
        }
        let result = Handle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_8d6f3(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SharedFunctionInfo>(
                heap_object,
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        rt::check!(Is_1cb5(result.internal_op_deref_const_a21ff()), V8_Fatal, c"Is<SharedFunctionInfo>(*result)");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            SharedFunctionInfo::StartPosition(result.internal_op_arrow_const_e867b().op_arrow()),
            FunctionLiteral::start_position(function_literal),
        );
        rt::check!(_cmp, V8_Fatal, c"result->StartPosition() == function_literal->start_position()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            SharedFunctionInfo::EndPosition(result.internal_op_arrow_const_e867b().op_arrow()),
            FunctionLiteral::end_position(function_literal),
        );
        rt::check!(_cmp, V8_Fatal, c"result->EndPosition() == function_literal->end_position()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            SharedFunctionInfo::function_literal_id(result.internal_op_arrow_const_e867b().op_arrow(), kRelaxedLoad),
            FunctionLiteral::function_literal_id(function_literal),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"result->function_literal_id(kRelaxedLoad) == function_literal->function_literal_id()"
        );
        let _cmp = base_CmpEQImpl_T_T_424_3247d(
            SharedFunctionInfo::syntax_kind(result.internal_op_arrow_const_e867b().op_arrow()),
            FunctionLiteral::syntax_kind(function_literal),
        );
        rt::check!(_cmp, V8_Fatal, c"result->syntax_kind() == function_literal->syntax_kind()");
        let _cmp = base_CmpEQImpl_T_T_424_3247d(
            SharedFunctionInfo::kind(result.internal_op_arrow_const_e867b().op_arrow()),
            FunctionLiteral::kind(function_literal),
        );
        rt::check!(_cmp, V8_Fatal, c"result->kind() == function_literal->kind()");
        FunctionLiteral::set_shared_function_info(function_literal, result);
        MaybeHandle::<SharedFunctionInfo>::new_T_39::<SharedFunctionInfo>(result)
    }

    pub unsafe fn FindSharedFunctionInfo_LocalIsolate(
        script: DirectHandle<Self>,
        isolate: *mut LocalIsolate,
        function_literal: *mut FunctionLiteral,
    ) -> MaybeHandle<SharedFunctionInfo> {
        let function_literal_id = FunctionLiteral::function_literal_id(function_literal);
        let _cmp = CmpGEImpl_i32_i32(function_literal_id, 0);
        rt::check!(_cmp, V8_Fatal, c"function_literal_id >= 0");
        // If this check fails, the problem is most probably the function id
        // renumbering done by AstFunctionLiteralIdReindexer; in particular, that
        // AstTraversalVisitor doesn't recurse properly in the construct which
        // triggers the mismatch.
        let _cmp = CmpLTImpl_u32_u32(
            function_literal_id as u32,
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                Self::infos(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow()
                    as *const FixedArrayBase,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"static_cast<uint32_t>(function_literal_id) < script->infos()->ulength().value()");
        let shared = TaggedArrayBase_WeakFixedArray_MaybeObject::internal_get_u32_AcquireLoadTag_const_546b8(
            Self::infos(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow()
                as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
            function_literal_id as u32,
            kAcquireLoad,
        );
        let mut heap_object = Tagged_HeapObject::new();
        if !shared
            .base
            .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
                &raw mut heap_object,
            )
            || IsUndefined_Tagged_HeapObject(heap_object)
        {
            return MaybeHandle::<SharedFunctionInfo>::new();
        }
        let result = Handle::<SharedFunctionInfo>::new_T_LocalIsolate_ptr(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SharedFunctionInfo>(
                heap_object,
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        rt::check!(Is_1cb5(result.internal_op_deref_const_a21ff()), V8_Fatal, c"Is<SharedFunctionInfo>(*result)");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            SharedFunctionInfo::StartPosition(result.internal_op_arrow_const_e867b().op_arrow()),
            FunctionLiteral::start_position(function_literal),
        );
        rt::check!(_cmp, V8_Fatal, c"result->StartPosition() == function_literal->start_position()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            SharedFunctionInfo::EndPosition(result.internal_op_arrow_const_e867b().op_arrow()),
            FunctionLiteral::end_position(function_literal),
        );
        rt::check!(_cmp, V8_Fatal, c"result->EndPosition() == function_literal->end_position()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            SharedFunctionInfo::function_literal_id(result.internal_op_arrow_const_e867b().op_arrow(), kRelaxedLoad),
            FunctionLiteral::function_literal_id(function_literal),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"result->function_literal_id(kRelaxedLoad) == function_literal->function_literal_id()"
        );
        let _cmp = base_CmpEQImpl_T_T_424_3247d(
            SharedFunctionInfo::syntax_kind(result.internal_op_arrow_const_e867b().op_arrow()),
            FunctionLiteral::syntax_kind(function_literal),
        );
        rt::check!(_cmp, V8_Fatal, c"result->syntax_kind() == function_literal->syntax_kind()");
        let _cmp = base_CmpEQImpl_T_T_424_3247d(
            SharedFunctionInfo::kind(result.internal_op_arrow_const_e867b().op_arrow()),
            FunctionLiteral::kind(function_literal),
        );
        rt::check!(_cmp, V8_Fatal, c"result->kind() == function_literal->kind()");
        FunctionLiteral::set_shared_function_info(function_literal, result);
        MaybeHandle::<SharedFunctionInfo>::new_T_39::<SharedFunctionInfo>(result)
    }
}

impl Script_Iterator_ {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        *(*this).iterator_() = WeakArrayList_Iterator_::new(Heap::script_list(Isolate::heap(isolate)));
    }

    pub unsafe fn Next(this: *mut Self) -> internal_Tagged_c3d49<Script, Tagged_HeapObject> {
        let o = Tagged_Object::new_TaggedImpl_1_usize(WeakArrayList_Iterator_::Next((*this).iterator_()).base);
        if o.base.op_ne::<1>(Tagged_Object::new().base) {
            return internal_Cast_Tagged_Object_SourceLocation_520_19179::<Script>(o, SourceLocation::CurrentIfDebug());
        }
        internal_Tagged_c3d49::<Script, Tagged_HeapObject>::new()
    }
}

impl Script {
    /// Retrieve source position from where eval was called.
    pub unsafe fn GetEvalPosition(isolate: *mut Isolate, script: DirectHandle<Self>) -> i32 {
        let mut position = Self::eval_from_position(script.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        if position < 0 {
            // Due to laziness, the position may not have been translated from code
            // offset yet, which would be encoded as negative integer. In that case,
            // translate and set the position.
            if !Self::has_eval_from_shared(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
                position = 0;
            } else {
                let shared = DirectHandle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_439a9(
                    Self::eval_from_shared(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    isolate,
                );
                SharedFunctionInfo::EnsureSourcePositionsAvailable(isolate, shared);
                position = AbstractCode::SourcePosition(
                    SharedFunctionInfo::abstract_code(
                        shared.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        isolate,
                    )
                    .op_arrow(),
                    isolate,
                    position.wrapping_neg(),
                );
            }
            Self::set_eval_from_position(script.op_arrow().internal_op_arrow_const_e867b().op_arrow(), position);
        }
        position
    }

    pub unsafe fn set_eval_from_shared(
        this: *mut Self,
        shared: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        Self::set_eval_from_shared_or_wrapped_arguments(
            this,
            internal_Tagged_351e1::<Union_FixedArray_8262, Tagged_HeapObject>::internal_new_T_674_418ab::<
                SharedFunctionInfo,
            >(shared),
            mode,
        );
    }

    pub unsafe fn eval_from_shared(this: *const Self) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        internal_Cast_T_SourceLocation_520_31341::<Union_FixedArray_8262, SharedFunctionInfo>(
            Self::eval_from_shared_or_wrapped_arguments(this),
            SourceLocation::CurrentIfDebug(),
        )
    }

    pub unsafe fn GetEvalOrigin(this: *mut Self) -> internal_Tagged_c3d49<Self, Tagged_HeapObject> {
        let mut origin_script = internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this);
        while Self::has_eval_from_shared(origin_script.op_arrow()) {
            let maybe_script = SharedFunctionInfo::script(Self::eval_from_shared(origin_script.op_arrow()).op_arrow());
            rt::check!(IsScript_Tagged_HeapObject(maybe_script), V8_Fatal, c"IsScript(maybe_script)");
            origin_script = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Self>(
                maybe_script,
                SourceLocation::CurrentIfDebug(),
            );
        }
        origin_script
    }

    pub unsafe fn GetLineEnds(
        ret: *mut SmallVector_i32_32,
        this: *const Self,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) {
        let src_obj = Tagged_Object::new_TaggedImpl_1_usize(Self::source(this).base.base);
        if IsString(src_obj) {
            String_::CalculateLineEndsVector(
                ret,
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                    src_obj,
                    SourceLocation::CurrentIfDebug(),
                ),
                true,
                no_gc,
            );
            return;
        }
        *ret = rt::zeroed!(SmallVector_i32_32);
        SmallVector_i32_32::ctor::<{ base_kInlineSize_ac348 }>(ret);
    }

    pub unsafe fn InitLineEndsInternal_Isolate(isolate: *mut Isolate, script: DirectHandle<Self>) {
        let src_obj = Tagged_Object::new_TaggedImpl_1_usize(
            Self::source(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base.base,
        );
        if !IsString(src_obj) {
            Self::set_line_ends(
                script.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                Tagged_Union_Smi_FixedArray::internal_new_T_674_d916f::<FixedArray>(
                    ReadOnlyRoots::new_Isolate_ptr(isolate).empty_fixed_array(),
                ),
                UPDATE_WRITE_BARRIER,
            );
        } else {
            let src = DirectHandle::<String_>::internal_new_T_Isolate_ptr_439a9(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                    src_obj,
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            let array = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(String_::CalculateLineEnds_Isolate(
                isolate, src, true,
            ));
            Self::set_line_ends(
                script.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                Tagged_Union_Smi_FixedArray::internal_new_T_674_97d97::<FixedArray>(
                    array.internal_op_deref_const_6bcd5(),
                ),
                UPDATE_WRITE_BARRIER,
            );
        }
    }

    pub unsafe fn InitLineEndsInternal_LocalIsolate(isolate: *mut LocalIsolate, script: DirectHandle<Self>) {
        let src_obj = Tagged_Object::new_TaggedImpl_1_usize(
            Self::source(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base.base,
        );
        if !IsString(src_obj) {
            Self::set_line_ends(
                script.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                Tagged_Union_Smi_FixedArray::internal_new_T_674_d916f::<FixedArray>(
                    ReadOnlyRoots::new_LocalIsolate_ptr(isolate).empty_fixed_array(),
                ),
                UPDATE_WRITE_BARRIER,
            );
        } else {
            let src = DirectHandle::<String_>::new_T_LocalIsolate_ptr(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                    src_obj,
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            let array = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(String_::CalculateLineEnds_LocalIsolate(
                isolate, src, true,
            ));
            Self::set_line_ends(
                script.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                Tagged_Union_Smi_FixedArray::internal_new_T_674_97d97::<FixedArray>(
                    array.internal_op_deref_const_6bcd5(),
                ),
                UPDATE_WRITE_BARRIER,
            );
        }
    }

    /// Will initialize the line ends if required.
    pub unsafe fn SetSource(isolate: *mut Isolate, script: DirectHandle<Self>, source: DirectHandle<String_>) {
        Self::set_source(
            script.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Union_String__Undefined::internal_new_T_674_418ab::<String_>(source.internal_op_deref_const_6bcd5()),
            UPDATE_WRITE_BARRIER,
        );
        if Isolate::NeedsSourcePositions(isolate) {
            Self::InitLineEnds(isolate, script);
        } else if Self::line_ends(script.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            .base
            .base
            .op_eq::<1>(ReadOnlyRoots::new_Isolate_ptr(isolate).empty_fixed_array().base.base.base)
        {
            Self::set_line_ends(
                script.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                Tagged_Union_Smi_FixedArray::internal_new_Tagged_Smi_674_36c61(Smi::zero()),
                UPDATE_WRITE_BARRIER,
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
    pub unsafe fn GetPositionInfo_DirectHandle_Script(
        script: DirectHandle<Self>,
        position: i32,
        info: *mut Script_PositionInfo,
        offset_flag: Script_OffsetFlag,
    ) -> bool {
        Self::InitLineEnds(Isolate::Current(), script);
        Self::GetPositionInfo(script.op_arrow().internal_op_arrow_const_e867b().op_arrow(), position, info, offset_flag)
    }

    /// Tells whether this script should be subject to debugging, e.g. for
    /// - scope inspection
    /// - internal break points
    /// - coverage and type profile
    /// - error stack trace
    pub unsafe fn IsSubjectToDebugging(this: *const Self) -> bool {
        match Self::type_(this) {
            script_type::kNormal | script_type::kWasm => return true,
            script_type::kNative | script_type::kInspector | script_type::kExtension => return false,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn IsUserJavaScript(this: *const Self) -> bool { Self::type_(this) == script_type::kNormal }

    pub unsafe fn TraceScriptRundown(this: *mut Self) {
        let isolate = Isolate::Current();
        let context_value = Context::debug_context_id(
            Isolate::native_context(isolate).internal_op_arrow_const_e867b().op_arrow() as *const Context,
        )
        .base;
        let contextId: i32 = if HeapObject::IsSmi_Object(context_value) { Smi::ToInt(context_value) } else { 0 };
        let mut value = TracedValue::Create();
        let _value = rt::guard(&raw mut value);
        TracedValue::SetInteger(value.op_arrow(), c"scriptId".as_ptr(), Self::id(this));
        TracedValue::SetInteger(value.op_arrow(), c"executionContextId".as_ptr(), contextId);
        {
            rt::temp!(t_1, string);
            TracedValue::SetString_string_ref(value.op_arrow(), c"isolate".as_ptr(), {
                to_string_usize(t_1.p(), Debug::IsolateId(Isolate::debug(isolate)));
                t_1.live()
            });
        }
        TracedValue::SetBoolean(value.op_arrow(), c"isModule".as_ptr(), Self::origin_options(this).IsModule());
        TracedValue::SetBoolean(value.op_arrow(), c"hasSourceUrl".as_ptr(), Self::HasSourceURLComment(this));
        if Self::HasValidSource(this) {
            if Self::HasSourceURLComment(this) {
                TracedValue::SetString(
                    value.op_arrow(),
                    c"sourceUrl".as_ptr(),
                    rt::scoped(String_::ToCString(
                        internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<String_, Undefined>, String_>(
                            Self::source_url(this),
                            SourceLocation::CurrentIfDebug(),
                        )
                        .op_arrow(),
                        std::ptr::null_mut::<usize>(),
                    ))
                    .0
                    .get(),
                );
            }
            if Self::HasSourceMappingURLComment(this) {
                let sourceMapUrl = internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                    Self::source_mapping_url(this),
                    SourceLocation::CurrentIfDebug(),
                );
                // Source maps can be huge. Don't ever put a huge data url source map in
                // the trace. Also omit unusually large regular URLs.
                let kMaxSourceMapUrlLength: i32 = 2048;
                if String_::length(sourceMapUrl.op_arrow()) > kMaxSourceMapUrlLength as u32 {
                    // Signal that there is a source map - clients may wish to request it by
                    // other means (such as via CDP) or otherwise warn that a source map was
                    // present but elided.
                    TracedValue::SetBoolean(value.op_arrow(), c"sourceMapUrlElided".as_ptr(), true);
                } else {
                    TracedValue::SetString(
                        value.op_arrow(),
                        c"sourceMapUrl".as_ptr(),
                        rt::scoped(String_::ToCString(sourceMapUrl.op_arrow(), std::ptr::null_mut::<usize>())).0.get(),
                    );
                }
            }
        }
        if IsString(Self::name(this)) {
            TracedValue::SetString(
                value.op_arrow(),
                c"url".as_ptr(),
                rt::scoped(String_::ToCString(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                        Self::name(this),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                    std::ptr::null_mut::<usize>(),
                ))
                .0
                .get(),
            );
        }
    }

    pub unsafe fn TraceScriptRundownSources(this: *mut Self) {
        let isolate = Isolate::Current();
        if !IsString_Tagged_HeapObject(Self::source(this).base) {
            return;
        }
        let source = internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<String_, Undefined>, String_>(
            Self::source(this),
            SourceLocation::CurrentIfDebug(),
        );
        let script_id = Self::id(this);
        let source_length = String_::length(source.op_arrow()) as i32;
        let kSourceMaxLength: i32 = 25000000; // 25mb
        let kSplitMaxLength: i32 = 1000000; // 1mb
        if source_length > kSourceMaxLength {
            let mut value = TracedValue::Create();
            let _value = rt::guard(&raw mut value);
            {
                rt::temp!(t_1, string);
                TracedValue::SetString_string_ref(value.op_arrow(), c"isolate".as_ptr(), {
                    to_string_usize(t_1.p(), Debug::IsolateId(Isolate::debug(isolate)));
                    t_1.live()
                });
            }
            TracedValue::SetInteger(value.op_arrow(), c"scriptId".as_ptr(), script_id);
            TracedValue::SetInteger(value.op_arrow(), c"length".as_ptr(), source_length);
            TracedValue::SetInteger(value.op_arrow(), c"limit".as_ptr(), kSourceMaxLength);
        } else if source_length <= kSplitMaxLength {
            let mut value = TracedValue::Create();
            let _value_2 = rt::guard(&raw mut value);
            {
                rt::temp!(t_2, string);
                TracedValue::SetString_string_ref(value.op_arrow(), c"isolate".as_ptr(), {
                    to_string_usize(t_2.p(), Debug::IsolateId(Isolate::debug(isolate)));
                    t_2.live()
                });
            }
            TracedValue::SetInteger(value.op_arrow(), c"scriptId".as_ptr(), script_id);
            TracedValue::SetInteger(value.op_arrow(), c"length".as_ptr(), source_length);
            TracedValue::SetString(
                value.op_arrow(),
                c"sourceText".as_ptr(),
                rt::scoped(String_::ToCString(source.op_arrow(), std::ptr::null_mut::<usize>())).0.get(),
            );
        } else {
            let split_count = (source_length / kSplitMaxLength).wrapping_add(1);
            for i in 0..split_count {
                let begin = i.wrapping_mul(kSplitMaxLength);
                let length = kSplitMaxLength.min(source_length.wrapping_sub(begin));
                let mut split_trace_value = TracedValue::Create();
                let _split_trace_value = rt::guard(&raw mut split_trace_value);
                TracedValue::SetInteger(split_trace_value.op_arrow(), c"splitIndex".as_ptr(), i);
                TracedValue::SetInteger(split_trace_value.op_arrow(), c"splitCount".as_ptr(), split_count);
                {
                    rt::temp!(t_3, string);
                    TracedValue::SetString_string_ref(split_trace_value.op_arrow(), c"isolate".as_ptr(), {
                        to_string_usize(t_3.p(), Debug::IsolateId(Isolate::debug(isolate)));
                        t_3.live()
                    });
                }
                TracedValue::SetInteger(split_trace_value.op_arrow(), c"scriptId".as_ptr(), script_id);
                TracedValue::SetString(
                    split_trace_value.op_arrow(),
                    c"sourceText".as_ptr(),
                    rt::scoped(String_::ToCString_u32(
                        source.op_arrow(),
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

    pub unsafe fn AddPositionInfoOffset(
        this: *const Self,
        info: *mut Script_PositionInfo,
        offset_flag: Script_OffsetFlag,
    ) {
        // Add offsets if requested.
        if offset_flag == script_offset_flag::kWithOffset {
            if (*info).line == 0 {
                (*info).column = (*info).column.wrapping_add(Self::column_offset(this));
            }
            (*info).line = (*info).line.wrapping_add(Self::line_offset(this));
        }
    }
}

pub unsafe fn GetPositionInfoSlowImpl_const_u8(
    source: base_Vector_d161b<u8>,
    mut position: i32,
    info: *mut Script_PositionInfo,
) -> bool {
    if position < 0 {
        position = 0;
    }
    let mut line: i32 = 0;
    let begin = cbegin::<u8>(source);
    let end = cend::<u8>(source);
    let mut line_begin = begin;
    while line_begin < end {
        let line_end = find_const_u8_ptr_i8(line_begin, end, &(b'\n' as i8));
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

pub unsafe fn GetPositionInfoSlowImpl_const_u16(
    source: base_Vector_d161b<u16>,
    mut position: i32,
    info: *mut Script_PositionInfo,
) -> bool {
    if position < 0 {
        position = 0;
    }
    let mut line: i32 = 0;
    let begin = cbegin::<u16>(source);
    let end = cend::<u16>(source);
    let mut line_begin = begin;
    while line_begin < end {
        let line_end = find_const_u16_ptr_i8(line_begin, end, &(b'\n' as i8));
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

pub unsafe fn GetPositionInfoSlow(
    script: internal_Tagged_c3d49<Script, Tagged_HeapObject>,
    position: i32,
    no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    info: *mut Script_PositionInfo,
) -> bool {
    if !IsString_Tagged_HeapObject(Script::source(script.op_arrow()).base) {
        return false;
    }
    let source = internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<String_, Undefined>, String_>(
        Script::source(script.op_arrow()),
        SourceLocation::CurrentIfDebug(),
    );
    let mut flat = rt::room!(String__FlatContent);
    String_::GetFlatContent(&raw mut flat, source.op_arrow(), no_gc);
    if String__FlatContent::IsOneByte(&raw const flat) {
        GetPositionInfoSlowImpl_const_u8(String__FlatContent::ToOneByteVector(&raw const flat), position, info)
    } else {
        GetPositionInfoSlowImpl_const_u16(String__FlatContent::ToUC16Vector(&raw const flat), position, info)
    }
}

pub unsafe fn GetLineEnd_SmallVector_i32_32_ref(vector: *const SmallVector_i32_32, line: i32) -> i32 {
    *SmallVector_i32_32::op_index_const(vector, line as usize)
}

pub unsafe fn GetLineEnd(array: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>, line: i32) -> i32 {
    Smi::ToInt(TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
        array.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
        line as u32,
    ))
}

pub unsafe fn GetLength_SmallVector_i32_32_ref(vector: *const SmallVector_i32_32) -> u32 {
    SmallVector_i32_32::size(vector) as u32
}

pub unsafe fn GetLength(array: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>) -> u32 {
    *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
        array.op_arrow() as *const FixedArrayBase
    ))
}

pub unsafe fn GetLineEndsContainerPositionInfo_SmallVector_i32_32(
    ends: *const SmallVector_i32_32,
    mut position: i32,
    info: *mut Script_PositionInfo,
    no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
) -> bool {
    let ends_len = GetLength_SmallVector_i32_32_ref(ends);
    if ends_len == 0 {
        return false;
    }
    // Return early on invalid positions. Negative positions behave as if 0 was
    // passed, and positions beyond the end of the script return as failure.
    if position < 0 {
        position = 0;
    } else if position > GetLineEnd_SmallVector_i32_32_ref(ends, ends_len.wrapping_sub(1) as i32) {
        return false;
    }
    // Determine line number by doing a binary search on the line ends array.
    if GetLineEnd_SmallVector_i32_32_ref(ends, 0) >= position {
        (*info).line = 0;
        (*info).line_start = 0;
        (*info).column = position;
    } else {
        let mut left: i32 = 0;
        let mut right = ends_len.wrapping_sub(1) as i32;
        while right > 0 {
            let mid = left.wrapping_add(right.wrapping_sub(left) / 2);
            if position > GetLineEnd_SmallVector_i32_32_ref(ends, mid) {
                left = mid.wrapping_add(1);
            } else if position <= GetLineEnd_SmallVector_i32_32_ref(ends, mid.wrapping_sub(1)) {
                right = mid.wrapping_sub(1);
            } else {
                (*info).line = mid;
                break;
            }
        }
        (*info).line_start = GetLineEnd_SmallVector_i32_32_ref(ends, (*info).line.wrapping_sub(1)).wrapping_add(1);
        (*info).column = position.wrapping_sub((*info).line_start);
    }
    true
}

pub unsafe fn GetLineEndsContainerPositionInfo_Tagged_FixedArray(
    ends: *const internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
    mut position: i32,
    info: *mut Script_PositionInfo,
    no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
) -> bool {
    let ends_len = GetLength(*ends);
    if ends_len == 0 {
        return false;
    }
    // Return early on invalid positions. Negative positions behave as if 0 was
    // passed, and positions beyond the end of the script return as failure.
    if position < 0 {
        position = 0;
    } else if position > GetLineEnd(*ends, ends_len.wrapping_sub(1) as i32) {
        return false;
    }
    // Determine line number by doing a binary search on the line ends array.
    if GetLineEnd(*ends, 0) >= position {
        (*info).line = 0;
        (*info).line_start = 0;
        (*info).column = position;
    } else {
        let mut left: i32 = 0;
        let mut right = ends_len.wrapping_sub(1) as i32;
        while right > 0 {
            let mid = left.wrapping_add(right.wrapping_sub(left) / 2);
            if position > GetLineEnd(*ends, mid) {
                left = mid.wrapping_add(1);
            } else if position <= GetLineEnd(*ends, mid.wrapping_sub(1)) {
                right = mid.wrapping_sub(1);
            } else {
                (*info).line = mid;
                break;
            }
        }
        (*info).line_start = GetLineEnd(*ends, (*info).line.wrapping_sub(1)).wrapping_add(1);
        (*info).column = position.wrapping_sub((*info).line_start);
    }
    true
}

impl Script {
    pub unsafe fn GetPositionInfoInternal_SmallVector_i32_32(
        this: *const Self,
        ends: *const SmallVector_i32_32,
        position: i32,
        info: *mut Script_PositionInfo,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> bool {
        if !GetLineEndsContainerPositionInfo_SmallVector_i32_32(ends, position, info, *no_gc) {
            return false;
        }
        // Line end is position of the linebreak character.
        (*info).line_end = GetLineEnd_SmallVector_i32_32_ref(ends, (*info).line);
        if (*info).line_end > 0 {
            let src = internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<String_, Undefined>, String_>(
                Self::source(this),
                SourceLocation::CurrentIfDebug(),
            );
            if String_::length(src.op_arrow()) >= (*info).line_end as u32
                && String_::Get(src.op_arrow(), (*info).line_end.wrapping_sub(1) as u32) == 13
            {
                (*info).line_end = (*info).line_end.wrapping_sub(1);
            }
        }
        true
    }

    pub unsafe fn GetPositionInfoInternal_Tagged_FixedArray(
        this: *const Self,
        ends: *const internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
        position: i32,
        info: *mut Script_PositionInfo,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> bool {
        if !GetLineEndsContainerPositionInfo_Tagged_FixedArray(ends, position, info, *no_gc) {
            return false;
        }
        // Line end is position of the linebreak character.
        (*info).line_end = GetLineEnd(*ends, (*info).line);
        if (*info).line_end > 0 {
            let src = internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<String_, Undefined>, String_>(
                Self::source(this),
                SourceLocation::CurrentIfDebug(),
            );
            if String_::length(src.op_arrow()) >= (*info).line_end as u32
                && String_::Get(src.op_arrow(), (*info).line_end.wrapping_sub(1) as u32) == 13
            {
                (*info).line_end = (*info).line_end.wrapping_sub(1);
            }
        }
        true
    }

    pub unsafe fn GetPositionInfo(
        this: *const Self,
        position: i32,
        info: *mut Script_PositionInfo,
        offset_flag: Script_OffsetFlag,
    ) -> bool {
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        // For wasm, we use the byte offset as the column.
        if Self::type_(this) == script_type::kWasm {
            let mut native_module = Self::wasm_native_module(this);
            let _native_module = rt::guard(&raw mut native_module);
            let module = NativeModule::module(CppGCManaged_Ptr::<NativeModule>::op_arrow(&raw mut native_module));
            if vector_WasmFunction::empty(&raw const (*module).functions) {
                return false;
            }
            (*info).line = 0;
            (*info).column = position;
            (*info).line_start =
                (*vector_WasmFunction::op_index_const(&raw const (*module).functions, 0)).code.offset() as i32;
            (*info).line_end =
                (*vector_WasmFunction::back_const(&raw const (*module).functions)).code.end_offset() as i32;
            return true;
        }
        if !Self::has_line_ends(this) {
            // Slow mode: we do not have line_ends. We have to iterate through source.
            if !GetPositionInfoSlow(
                internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this),
                position,
                &raw const no_gc,
                info,
            ) {
                return false;
            }
        } else {
            let ends = internal_Cast_T_SourceLocation_520_7b03b::<internal_Union_e13b5<Smi, FixedArray>, FixedArray>(
                Self::line_ends(this),
                SourceLocation::CurrentIfDebug(),
            );
            if !Self::GetPositionInfoInternal_Tagged_FixedArray(this, &raw const ends, position, info, &raw const no_gc)
            {
                return false;
            }
        }
        Self::AddPositionInfoOffset(this, info, offset_flag);
        true
    }

    pub unsafe fn GetPositionInfoWithLineEnds(
        this: *const Self,
        position: i32,
        info: *mut Script_PositionInfo,
        line_ends: *const SmallVector_i32_32,
        offset_flag: Script_OffsetFlag,
    ) -> bool {
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        if !Self::GetPositionInfoInternal_SmallVector_i32_32(this, line_ends, position, info, &raw const no_gc) {
            return false;
        }
        Self::AddPositionInfoOffset(this, info, offset_flag);
        true
    }

    pub unsafe fn GetLineColumnWithLineEnds(
        position: i32,
        line: *mut i32,
        column: *mut i32,
        line_ends: *const SmallVector_i32_32,
    ) -> bool {
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let mut info = Script_PositionInfo::new();
        if !GetLineEndsContainerPositionInfo_SmallVector_i32_32(line_ends, position, &raw mut info, no_gc) {
            *line = -1;
            *column = -1;
            return false;
        }
        *line = info.line;
        *column = info.column;
        true
    }

    /// Wrappers for GetPositionInfo
    pub unsafe fn GetColumnNumber_DirectHandle_Script(script: DirectHandle<Self>, code_pos: i32) -> i32 {
        let mut info = Script_PositionInfo::new();
        Self::GetPositionInfo_DirectHandle_Script(script, code_pos, &raw mut info, script_offset_flag::kWithOffset);
        info.column
    }

    pub unsafe fn GetColumnNumber(this: *const Self, code_pos: i32) -> i32 {
        let mut info = Script_PositionInfo::new();
        Self::GetPositionInfo(this, code_pos, &raw mut info, script_offset_flag::kWithOffset);
        info.column
    }

    pub unsafe fn GetLineNumber_DirectHandle_Script(script: DirectHandle<Self>, code_pos: i32) -> i32 {
        let mut info = Script_PositionInfo::new();
        Self::GetPositionInfo_DirectHandle_Script(script, code_pos, &raw mut info, script_offset_flag::kWithOffset);
        info.line
    }

    pub unsafe fn GetLineNumber(this: *const Self, code_pos: i32) -> i32 {
        let mut info = Script_PositionInfo::new();
        Self::GetPositionInfo(this, code_pos, &raw mut info, script_offset_flag::kWithOffset);
        info.line
    }

    pub unsafe fn GetNameOrSourceURL(this: *mut Self) -> Tagged_Object {
        // Keep in sync with ScriptNameOrSourceURL in messages.js.
        if !IsUndefined_Tagged_HeapObject(Self::source_url(this).base) {
            return Tagged_Object::new_TaggedImpl_1_usize(Self::source_url(this).base.base);
        }
        Self::name(this)
    }

    pub unsafe fn GetScriptHash(
        isolate: *mut Isolate,
        script: DirectHandle<Self>,
        forceForInspector: bool,
    ) -> DirectHandle<String_> {
        if Self::origin_options(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()).IsOpaque()
            && !forceForInspector
        {
            return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_empty_string_2ea47(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
        let maybe_source_hash = Tagged_Object::new_TaggedImpl_1_usize(
            Self::source_hash(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base.base,
        );
        if IsString(maybe_source_hash) {
            let precomputed = DirectHandle::<String_>::internal_new_T_Isolate_ptr_439a9(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                    maybe_source_hash,
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            if String_::length(precomputed.op_arrow().internal_op_arrow_const_e867b().op_arrow()) > 0 {
                return precomputed;
            }
        }
        let maybe_script_source = Tagged_Object::new_TaggedImpl_1_usize(
            Self::source(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base.base,
        );
        if !IsString(maybe_script_source) {
            return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_empty_string_2ea47(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
        let src_text = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<String_>(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                maybe_script_source,
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        rt::local!(formatted_hash, [i8; kSizeOfFormattedSha256Digest]);
        let mut string_val = String_::ToCString(
            src_text.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            std::ptr::null_mut::<usize>(),
        );
        let _string_val = rt::guard(&raw mut string_val);
        let len: usize = rt::strlen(string_val.get());
        rt::local!(hash, [u8; kSizeOfSha256Digest]);
        SHA256_hash(string_val.get() as *const rt::c_void, len, hash as *mut u8);
        FormatBytesToHex(
            formatted_hash as *mut i8,
            kSizeOfFormattedSha256Digest,
            hash as *const u8,
            kSizeOfSha256Digest,
        );
        (*formatted_hash)[64] = 0;
        let result = DirectHandle::<String_>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                formatted_hash as *const i8,
                allocation_type::kYoung,
            ),
        );
        Self::set_source_hash(
            script.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Union_String__Undefined::internal_new_T_674_418ab::<String_>(result.internal_op_deref_const_6bcd5()),
            UPDATE_WRITE_BARRIER,
        );
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Script {
    pub base: Struct,
    pub source_: TaggedMember_Union_String__Undefined,
    pub name_: TaggedMember_Object,
    pub line_offset_: TaggedMember_Smi,
    pub column_offset_: TaggedMember_Smi,
    pub script_type_: TaggedMember_Smi,
    pub line_ends_: TaggedMember_Union_Smi_FixedArray,
    pub id_: TaggedMember_Smi,
    pub eval_from_shared_or_wrapped_arguments_: TaggedMember_0049,
    pub eval_from_position_: TaggedMember_Union_Smi_CppGCManagedBase,
    pub eval_from_scope_info_: TaggedMember_Union_ScopeInfo_Undefined,
    pub infos_: TaggedMember_0392,
    pub compiled_lazy_function_positions_: TaggedMember_Union_ArrayList_Undefined,
    pub flags_: SmiBitFieldMember<Script_Flags>,
    pub source_url_: TaggedMember_Union_String__Undefined,
    pub source_mapping_url_: TaggedMember_Object,
    pub debug_id_: TaggedMember_Union_String__Undefined,
    pub host_defined_options_: TaggedMember_FixedArray,
    pub source_hash_: TaggedMember_Union_String__Undefined,
}

impl Script {
    /// Script ID used for temporary scripts, which shouldn't be added to the
    /// script list.
    pub const kTemporaryScriptId: i32 = -2;
}

/// Script types.
pub type Script_Type = i32;
pub mod script_type {
    pub const kNative: i32 = 0;
    pub const kExtension: i32 = 1;
    pub const kNormal: i32 = 2;
    pub const kWasm: i32 = 3;
    pub const kInspector: i32 = 4;
}

/// Script compilation state.
pub type Script_CompilationState = i32;
pub mod script_compilation_state {
    pub const kInitial: i32 = 0;
    pub const kCompiled: i32 = 1;
}

/// Script compilation kinds.
pub type Script_CompilationKind = i32;
pub mod script_compilation_kind {
    pub const kHost: i32 = 0;
    pub const kDirectEval: i32 = 1;
    pub const kIndirectEval: i32 = 2;
    pub const kFunctionConstructor: i32 = 3;
    pub const kWrapped: i32 = 4;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Script_Flags {
    pub base: BitFieldGroup<Script_Flags, u32>,
}

impl Script_Flags {
    #[inline]
    pub unsafe fn new_u32(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::new_T(p1) } }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: BitFieldGroup::<Self, u32>::internal_new_19a1f() } }

    #[inline]
    pub unsafe fn compilation_kind(self) -> Script_CompilationKind {
        self.base
            .internal_get_const_64_83e79::<0, 3, { BitField_HourCycle_0_3::base_kMask_5d0cf }, { base_kShift_185f4 }>()
    }

    #[inline]
    pub unsafe fn with_compilation_kind(self, value: Script_CompilationKind) -> Self {
        self.base.internal_with_T_const_70_52f83::<0, 3, { BitField_HourCycle_0_3::base_kMask_5d0cf }, { base_kShift_185f4 }>(value)
    }

    #[inline]
    pub unsafe fn compilation_state(self) -> Script_CompilationState {
        self.base.internal_get_const_64_83e79::<3, 1, { BitField_LanguageDisplay_3_1::base_kMask_bf821 }, { base_kShift_26d4c }>()
    }

    #[inline]
    pub unsafe fn with_compilation_state(self, value: Script_CompilationState) -> Self {
        self.base.internal_with_T_const_70_52f83::<3, 1, { BitField_LanguageDisplay_3_1::base_kMask_bf821 }, { base_kShift_26d4c }>(value)
    }

    #[inline]
    pub unsafe fn is_repl_mode(self) -> bool {
        self.base.internal_get_const_64_fa84f::<4, { BitField_bool_4_1::base_kMask_3af7d }>()
    }

    #[inline]
    pub unsafe fn with_is_repl_mode(self, value: bool) -> Self {
        self.base
            .internal_with_bool_const_70_25b8f::<4, { BitField_bool_4_1::base_kMask_3af7d }, { base_kShift_148a0 }>(
                value,
            )
    }

    #[inline]
    pub unsafe fn origin_options(self) -> i32 {
        self.base.internal_get_const_64_83e79::<5, 4, { BitField_i32_5_4::base_kMask_276eb }, { base_kShift_aba77 }>()
    }

    #[inline]
    pub unsafe fn with_origin_options(self, value: i32) -> Self { self.base.with_BitField_i32_5_4(value) }

    #[inline]
    pub unsafe fn break_on_entry(self) -> bool {
        self.base.internal_get_const_64_fa84f::<9, { BitField_bool_9_1::base_kMask_fa0a0 }>()
    }

    #[inline]
    pub unsafe fn with_break_on_entry(self, value: bool) -> Self {
        self.base
            .internal_with_bool_const_70_25b8f::<9, { BitField_bool_9_1::base_kMask_fa0a0 }, { base_kShift_2d3a5 }>(
                value,
            )
    }

    #[inline]
    pub unsafe fn produce_compile_hints(self) -> bool {
        self.base.internal_get_const_64_fa84f::<10, { BitField_bool_10_1::base_kMask_687a2 }>()
    }

    #[inline]
    pub unsafe fn with_produce_compile_hints(self, value: bool) -> Self {
        self.base
            .internal_with_bool_const_70_25b8f::<10, { BitField_bool_10_1::base_kMask_687a2 }, { base_kShift_f0bc7 }>(
                value,
            )
    }

    #[inline]
    pub unsafe fn deserialized(self) -> bool {
        self.base.internal_get_const_64_fa84f::<11, { BitField_bool_11_1::base_kMask_6d536 }>()
    }

    #[inline]
    pub unsafe fn with_deserialized(self, value: bool) -> Self {
        self.base
            .internal_with_bool_const_70_25b8f::<11, { BitField_bool_11_1::base_kMask_6d536 }, { base_kShift_59609 }>(
                value,
            )
    }

    #[inline]
    pub unsafe fn outer_language_mode(self) -> LanguageMode {
        self.base.internal_get_const_64_fa84f::<12, { BitField_bool_12_1::base_kMask_57f1c }>()
    }

    #[inline]
    pub unsafe fn with_outer_language_mode(self, value: LanguageMode) -> Self {
        self.base.with_BitField_LanguageMode_12_1(value)
    }

    #[inline]
    pub unsafe fn is_embedded(self) -> bool {
        self.base.internal_get_const_64_fa84f::<13, { BitField_bool_13_1::base_kMask_b12a8 }>()
    }

    #[inline]
    pub unsafe fn with_is_embedded(self, value: bool) -> Self {
        self.base
            .internal_with_bool_const_70_25b8f::<13, { BitField_bool_13_1::base_kMask_b12a8 }, { base_kShift_6949d }>(
                value,
            )
    }
}

/// Carries information about a source position.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Script_PositionInfo {
    /// Zero-based line number.
    pub line: i32,
    /// Zero-based column number.
    pub column: i32,
    /// Position of first character in line.
    pub line_start: i32,
    /// Position of final linebreak character in line.
    pub line_end: i32,
}

impl Script_PositionInfo {
    #[inline]
    pub unsafe fn new() -> Self { Self { line: -1, column: -1, line_start: -1, line_end: -1 } }
}

/// Specifies whether to add offsets to position infos.
pub type Script_OffsetFlag = i32;
pub mod script_offset_flag {
    pub const kNoOffset: i32 = 0;
    pub const kWithOffset: i32 = 1;
}

/// Iterate over all script objects on the heap.
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct Script_Iterator_ {
    pub iterator__bytes: [u8; 16],
}

impl Script_Iterator_ {
    #[inline(always)]
    pub unsafe fn iterator_(&self) -> *mut WeakArrayList_Iterator_ { &raw const *self as *mut WeakArrayList_Iterator_ }
}
