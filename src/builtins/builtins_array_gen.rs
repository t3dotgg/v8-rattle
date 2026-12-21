// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-array-gen.cc, src/builtins/builtins-array-gen.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::codegen::tnode::TNode;
use crate::src::objects::contexts::ContextField;
use rt::{Place as _, Text as _};
#[cfg(feature = "builtins")]
use crate::lib::functional::{function_26, function_34};
#[cfg(feature = "builtins")]
use crate::src::builtins::builtins_constructor_gen::ConstructorBuiltinsAssembler;
#[cfg(feature = "builtins")]
use crate::src::builtins::builtins_descriptors::{
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_124,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_64,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_65,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_66,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_67,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_68,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_69,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_70,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_71,
};
#[cfg(feature = "builtins")]
use crate::src::builtins::builtins_string_gen::StringBuiltinsAssembler;
#[cfg(feature = "builtins")]
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_1014_VALUE, SOURCE_LOCATION_IMPL_1024_VALUE, SOURCE_LOCATION_IMPL_1025_VALUE,
    SOURCE_LOCATION_IMPL_1027_VALUE, SOURCE_LOCATION_IMPL_1028_VALUE, SOURCE_LOCATION_IMPL_1069_VALUE,
    SOURCE_LOCATION_IMPL_107_VALUE, SOURCE_LOCATION_IMPL_1093_VALUE, SOURCE_LOCATION_IMPL_1113_VALUE,
    SOURCE_LOCATION_IMPL_1132_VALUE, SOURCE_LOCATION_IMPL_1135_VALUE, SOURCE_LOCATION_IMPL_1149_VALUE,
    SOURCE_LOCATION_IMPL_1155_VALUE, SOURCE_LOCATION_IMPL_1161_VALUE, SOURCE_LOCATION_IMPL_1163_VALUE,
    SOURCE_LOCATION_IMPL_1193_VALUE, SOURCE_LOCATION_IMPL_1211_VALUE, SOURCE_LOCATION_IMPL_1217_VALUE,
    SOURCE_LOCATION_IMPL_1243_VALUE, SOURCE_LOCATION_IMPL_1292_VALUE, SOURCE_LOCATION_IMPL_1306_VALUE,
    SOURCE_LOCATION_IMPL_1347_VALUE, SOURCE_LOCATION_IMPL_1350_VALUE, SOURCE_LOCATION_IMPL_1370_VALUE,
    SOURCE_LOCATION_IMPL_1395_VALUE, SOURCE_LOCATION_IMPL_1403_VALUE, SOURCE_LOCATION_IMPL_1443_VALUE,
    SOURCE_LOCATION_IMPL_1447_VALUE, SOURCE_LOCATION_IMPL_1449_VALUE, SOURCE_LOCATION_IMPL_144_VALUE,
    SOURCE_LOCATION_IMPL_1521_VALUE, SOURCE_LOCATION_IMPL_1586_VALUE, SOURCE_LOCATION_IMPL_1598_VALUE,
    SOURCE_LOCATION_IMPL_1657_VALUE, SOURCE_LOCATION_IMPL_1666_VALUE, SOURCE_LOCATION_IMPL_1669_VALUE,
    SOURCE_LOCATION_IMPL_166_VALUE, SOURCE_LOCATION_IMPL_1680_VALUE, SOURCE_LOCATION_IMPL_1686_VALUE,
    SOURCE_LOCATION_IMPL_1704_VALUE, SOURCE_LOCATION_IMPL_1711_VALUE, SOURCE_LOCATION_IMPL_1720_VALUE,
    SOURCE_LOCATION_IMPL_1742_VALUE, SOURCE_LOCATION_IMPL_1836_VALUE, SOURCE_LOCATION_IMPL_1841_VALUE,
    SOURCE_LOCATION_IMPL_185_VALUE, SOURCE_LOCATION_IMPL_1872_VALUE, SOURCE_LOCATION_IMPL_1887_VALUE,
    SOURCE_LOCATION_IMPL_1889_VALUE, SOURCE_LOCATION_IMPL_1914_VALUE, SOURCE_LOCATION_IMPL_1988_VALUE,
    SOURCE_LOCATION_IMPL_198_VALUE, SOURCE_LOCATION_IMPL_2004_VALUE, SOURCE_LOCATION_IMPL_2006_VALUE,
    SOURCE_LOCATION_IMPL_2022_VALUE, SOURCE_LOCATION_IMPL_2033_VALUE, SOURCE_LOCATION_IMPL_2100_VALUE,
    SOURCE_LOCATION_IMPL_215_VALUE, SOURCE_LOCATION_IMPL_225_VALUE, SOURCE_LOCATION_IMPL_231_VALUE,
    SOURCE_LOCATION_IMPL_233_VALUE, SOURCE_LOCATION_IMPL_238_VALUE, SOURCE_LOCATION_IMPL_244_VALUE,
    SOURCE_LOCATION_IMPL_249_VALUE, SOURCE_LOCATION_IMPL_265_VALUE, SOURCE_LOCATION_IMPL_294_VALUE,
    SOURCE_LOCATION_IMPL_305_VALUE, SOURCE_LOCATION_IMPL_313_VALUE, SOURCE_LOCATION_IMPL_322_VALUE,
    SOURCE_LOCATION_IMPL_328_VALUE, SOURCE_LOCATION_IMPL_346_VALUE, SOURCE_LOCATION_IMPL_353_VALUE,
    SOURCE_LOCATION_IMPL_36_VALUE, SOURCE_LOCATION_IMPL_373_VALUE, SOURCE_LOCATION_IMPL_402_VALUE,
    SOURCE_LOCATION_IMPL_423_VALUE, SOURCE_LOCATION_IMPL_426_VALUE, SOURCE_LOCATION_IMPL_427_VALUE,
    SOURCE_LOCATION_IMPL_472_VALUE, SOURCE_LOCATION_IMPL_478_VALUE, SOURCE_LOCATION_IMPL_47_VALUE,
    SOURCE_LOCATION_IMPL_488_VALUE, SOURCE_LOCATION_IMPL_48_VALUE, SOURCE_LOCATION_IMPL_520_VALUE,
    SOURCE_LOCATION_IMPL_530_VALUE, SOURCE_LOCATION_IMPL_538_VALUE, SOURCE_LOCATION_IMPL_597_VALUE,
    SOURCE_LOCATION_IMPL_620_VALUE, SOURCE_LOCATION_IMPL_65_VALUE, SOURCE_LOCATION_IMPL_662_VALUE,
    SOURCE_LOCATION_IMPL_663_VALUE, SOURCE_LOCATION_IMPL_66_VALUE, SOURCE_LOCATION_IMPL_68_VALUE,
    SOURCE_LOCATION_IMPL_704_VALUE, SOURCE_LOCATION_IMPL_734_VALUE, SOURCE_LOCATION_IMPL_773_VALUE,
    SOURCE_LOCATION_IMPL_785_VALUE, SOURCE_LOCATION_IMPL_798_VALUE, SOURCE_LOCATION_IMPL_802_VALUE,
    SOURCE_LOCATION_IMPL_803_VALUE, SOURCE_LOCATION_IMPL_809_VALUE, SOURCE_LOCATION_IMPL_814_VALUE,
    SOURCE_LOCATION_IMPL_821_VALUE, SOURCE_LOCATION_IMPL_822_VALUE, SOURCE_LOCATION_IMPL_834_VALUE,
    SOURCE_LOCATION_IMPL_843_VALUE, SOURCE_LOCATION_IMPL_87_VALUE, SOURCE_LOCATION_IMPL_891_VALUE,
    SOURCE_LOCATION_IMPL_924_VALUE, SOURCE_LOCATION_IMPL_976_VALUE, SOURCE_LOCATION_IMPL_989_VALUE,
};
#[cfg(feature = "builtins")]
use crate::src::builtins::copies::src::codegen::tnode::{
    PHI_MACHINE_REPRESENTATION_OF_FLOAT64_T, PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T,
    PHI_MACHINE_REPRESENTATION_OF_JS_ARRAY,
};
#[cfg(feature = "builtins")]
use crate::src::codegen::code_stub_assembler::{CodeStubArguments, CodeStubAssembler};
#[cfg(feature = "builtins")]
use crate::src::codegen::interface_descriptors::{
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_11, ArrayIncludesHoleyDoublesDescriptorParameterIndices_12,
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_13, ArrayIncludesHoleyDoublesDescriptorParameterIndices_14,
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_18, ArrayIncludesHoleyDoublesDescriptorParameterIndices_2,
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_3, ArrayIncludesHoleyDoublesDescriptorParameterIndices_4,
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_5, ArrayIncludesHoleyDoublesDescriptorParameterIndices_57,
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_58,
};
#[cfg(not(feature = "libv8.so"))]
use crate::instance_types;
#[cfg(not(feature = "libv8.so"))]
use crate::builtin_definitions::builtin;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_internal::HEAP_OBJECT_TAG;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::functional::{__policy_storage, function};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::initializer_list::initializer_list;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::list::{list, ne};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::allocator;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::optional::{NULLOPT, optional_3};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::source_location::source_location;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::utility::{make_pair, pair, swap_mut};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::vector::vector;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BitField};
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::flags::Flags;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::strong_alias::StrongAlias;
#[cfg(not(feature = "libv8.so"))]
use crate::src::builtins::builtins::{Builtin, Generate};
#[cfg(not(feature = "libv8.so"))]
use crate::src::builtins::builtins_constructor::ConstructorBuiltins;
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::bailout_reason::AbortReason;
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::callable::Callable;
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::code_factory::{AllocationSiteOverrideMode, CodeFactory};
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::code_stub_assembler::{AllocationFlag, ForEachDirection, HoleConversionMode, IndexAdvanceMode};
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::external_reference::ExternalReference;
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::interface_descriptors::{
    ArrayConstructorDescriptorParameterIndices, ArrayIncludesHoleyDoublesDescriptorParameterIndices_6,
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_7, ArrayNArgumentsConstructorDescriptor,
    ArrayNArgumentsConstructorDescriptorParameterIndices, ArrayNoArgumentConstructorDescriptorParameterIndices,
    ArraySingleArgumentConstructorDescriptorParameterIndices,
    CreateFromSlowBoilerplateHelperDescriptorParameterIndices, JSTrampolineDescriptorParameterIndices,
};
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::tnode::{
    BoolT, Float64T, Int32T, IntPtrT, MachineRepresentationOf, MachineTypeOfUnion, MachineTypeOf_2,
    PHI_MACHINE_REPRESENTATION_OF, PHI_MACHINE_REPRESENTATION_OF_BOOLEAN, PHI_MACHINE_REPRESENTATION_OF_JS_ANY,
    PHI_MACHINE_REPRESENTATION_OF_NUMBER, PHI_MACHINE_REPRESENTATION_OF_OBJECT,
    PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T, PairT, Uint32T, UintPtrT,
};
#[cfg(not(feature = "libv8.so"))]
use crate::src::common::globals::{
    AllocationSiteMode, BranchHint, GotoHint, IterationKind, KeyedAccessStoreMode, MAX_SAFE_INTEGER, MAX_UINT32,
    TAGGED_SIZE, TypedArrayAccessMode,
};
#[cfg(not(feature = "libv8.so"))]
use crate::src::common::message_template::MessageTemplate;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::code_assembler::{
    CheckBounds, CodeAssembler, CodeAssemblerCheckedNode, CodeAssemblerLabel, CodeAssemblerLabelType,
    CodeAssemblerState, TypedCodeAssemblerVariable, cast, cast_2,
};
#[cfg(not(feature = "libv8.so"))]
use crate::src::handles::handles::Handle_2;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::allocation_site::AllocationSite;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::code::Code;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::contexts::{Context, NativeContext};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::elements_kind::{
    ElementsKind, get_corresponding_non_rab_gsab_elements_kind, get_fast_elements_kind_from_sequence_index,
    get_holey_elements_kind, get_initial_fast_elements_kind, get_sequence_index_from_fast_elements_kind,
    is_bigint_typed_array_elements_kind, is_rab_gsab_typed_array_elements_kind,
};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::feedback_vector::FeedbackVector;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::fixed_array::FixedArray;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::fixed_array_base::FixedArrayBase;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::fixed_primitive_array::FixedDoubleArray;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::heap_number::HeapNumber;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::heap_object::HeapObject;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::js_array::{JSArray, JSArrayIterator};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSTypedArray};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::js_function::JSFunction;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::js_objects::{JSObject, JSReceiver};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::literal_objects::{ArrayBoilerplateDescription, ObjectBoilerplateDescription};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::map::Map;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::objects::{Object, WriteBarrierMode};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::oddball::{Boolean, Oddball};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::smi::Smi;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::string::String;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::tagged_index::TaggedIndex;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::union::{JSAny, JSAnyNotSmi, MaybeObject, Number, UnionHeapObject};
#[cfg(not(feature = "libv8.so"))]
use crate::src::runtime::runtime::FunctionId;
#[cfg(not(feature = "libv8.so"))]
use crate::src::zone::zone_containers::CodeAssemblerVariableList;
#[cfg(not(feature = "libv8.so"))]
use rt::{Ptr, offset_of};

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBuiltinsAssembler {
    pub base: CodeStubAssembler,
    pub callbackfn: TNode<Object>,
    pub o: TNode<JSReceiver>,
    pub this_arg: TNode<JSAny>,
    pub len: TNode<UintPtrT>,
    pub context: TNode<Context>,
    pub receiver: TNode<JSAny>,
    pub argc: TNode<IntPtrT>,
    pub fast_typed_array_target: TNode<BoolT>,
    pub name: Ptr<i8>,
    pub k: TypedCodeAssemblerVariable<UintPtrT>,
    pub a: TypedCodeAssemblerVariable<JSAny>,
    pub fully_spec_compliant: CodeAssemblerLabel,
    pub source_elements_kind: ElementsKind,
}

#[cfg(feature = "builtins")]
rt::derives!(ArrayBuiltinsAssembler, base: CodeStubAssembler);

#[cfg(feature = "builtins")]
impl ArrayBuiltinsAssembler {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.fully_spec_compliant.destroy();
        self.a.destroy();
        self.k.destroy();
        CodeStubAssembler::destroy(self);
    }

    pub unsafe fn typed_array_map_result_generator_plain(p0: *mut Self) { (*p0).typed_array_map_result_generator() }

    pub unsafe fn typed_array_map_processor_plain(p0: *mut Self, p1: usize, p2: usize) -> TNode<JSAny> {
        (*p0).typed_array_map_processor(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    #[inline]
    pub unsafe fn call_js_array_array_join_concat_to_sequential_string(
        &self,
        fixed_array: TNode<FixedArray>,
        length: TNode<IntPtrT>,
        sep: TNode<String>,
        dest: TNode<String>,
    ) -> TNode<String> {
        let func = self.external_constant(ExternalReference::jsarray_array_join_concat_to_sequential_string());
        let isolate_ptr = self.external_constant(ExternalReference::isolate_address());
        self.unchecked_cast::<String>(
            self.call_c_function_with_5_cargs::<ExternalReference, FixedArray, IntPtrT, String, String>(
                func.to_node_ptr(),
                optional_3::from_value(/* <return> String */ MachineType::AnyTagged()),
                make_pair::<MachineType, Ptr<TNode<ExternalReference>>, _, _, MachineType, TNode<ExternalReference>>(
                    MachineType::Pointer(),
                    isolate_ptr,
                ),
                make_pair::<MachineType, Ptr<TNode<FixedArray>>, _, _, MachineType, TNode<FixedArray>>(
                    MachineType::AnyTagged(),
                    fixed_array,
                ),
                make_pair::<MachineType, Ptr<TNode<IntPtrT>>, _, _, MachineType, TNode<IntPtrT>>(
                    MachineType::IntPtr(),
                    length,
                ),
                make_pair::<MachineType, Ptr<TNode<String>>, _, _, MachineType, TNode<String>>(
                    MachineType::AnyTagged(),
                    sep,
                ),
                make_pair::<MachineType, Ptr<TNode<String>>, _, _, MachineType, TNode<String>>(
                    MachineType::AnyTagged(),
                    dest,
                ),
            ),
        )
    }

    #[inline]
    pub unsafe fn context(&self) -> TNode<Context> { self.context }

    #[inline]
    pub unsafe fn argc(&self) -> TNode<IntPtrT> { self.argc }

    #[inline]
    pub unsafe fn o(&self) -> TNode<JSReceiver> { self.o }

    #[inline]
    pub unsafe fn len(&self) -> TNode<UintPtrT> { self.len }

    #[inline]
    pub unsafe fn callbackfn(&self) -> TNode<Object> { self.callbackfn }

    #[inline]
    pub unsafe fn this_arg(&self) -> TNode<JSAny> { self.this_arg }

    #[inline]
    pub unsafe fn a(&self) -> TNode<JSAny> { self.a.value() }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArrayBuiltinsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayBuiltinsAssembler) { ArrayBuiltinsAssembler::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBuiltins {
    pub _empty: u8,
}

pub type ArrayFromAsyncIterableResolveContextSlots = u32;
impl ArrayBuiltins {
    pub const ARRAY_FROM_ASYNC_ITERABLE_RESOLVE_RESUME_STATE_STEP_SLOT: ArrayFromAsyncIterableResolveContextSlots =
        ContextField::MIN_CONTEXT_SLOTS as u32;
    pub const ARRAY_FROM_ASYNC_ITERABLE_RESOLVE_RESUME_STATE_AWAITED_VALUE_SLOT:
        ArrayFromAsyncIterableResolveContextSlots = Self::ARRAY_FROM_ASYNC_ITERABLE_RESOLVE_RESUME_STATE_STEP_SLOT + 1;
    pub const ARRAY_FROM_ASYNC_ITERABLE_RESOLVE_RESUME_STATE_INDEX_SLOT: ArrayFromAsyncIterableResolveContextSlots =
        Self::ARRAY_FROM_ASYNC_ITERABLE_RESOLVE_RESUME_STATE_AWAITED_VALUE_SLOT + 1;
    pub const ARRAY_FROM_ASYNC_ITERABLE_RESOLVE_PROMISE_SLOT: ArrayFromAsyncIterableResolveContextSlots =
        Self::ARRAY_FROM_ASYNC_ITERABLE_RESOLVE_RESUME_STATE_INDEX_SLOT + 1;
    pub const ARRAY_FROM_ASYNC_ITERABLE_RESOLVE_PROMISE_FUNCTION_SLOT: ArrayFromAsyncIterableResolveContextSlots =
        Self::ARRAY_FROM_ASYNC_ITERABLE_RESOLVE_PROMISE_SLOT + 1;
    pub const ARRAY_FROM_ASYNC_ITERABLE_RESOLVE_ON_FULFILLED_FUNCTION_SLOT: ArrayFromAsyncIterableResolveContextSlots =
        Self::ARRAY_FROM_ASYNC_ITERABLE_RESOLVE_PROMISE_FUNCTION_SLOT + 1;
    pub const ARRAY_FROM_ASYNC_ITERABLE_RESOLVE_ON_REJECTED_FUNCTION_SLOT: ArrayFromAsyncIterableResolveContextSlots =
        Self::ARRAY_FROM_ASYNC_ITERABLE_RESOLVE_ON_FULFILLED_FUNCTION_SLOT + 1;
    pub const ARRAY_FROM_ASYNC_ITERABLE_RESOLVE_RESULT_ARRAY_SLOT: ArrayFromAsyncIterableResolveContextSlots =
        Self::ARRAY_FROM_ASYNC_ITERABLE_RESOLVE_ON_REJECTED_FUNCTION_SLOT + 1;
    pub const ARRAY_FROM_ASYNC_ITERABLE_RESOLVE_ITERATOR_SLOT: ArrayFromAsyncIterableResolveContextSlots =
        Self::ARRAY_FROM_ASYNC_ITERABLE_RESOLVE_RESULT_ARRAY_SLOT + 1;
    pub const ARRAY_FROM_ASYNC_ITERABLE_RESOLVE_NEXT_METHOD_SLOT: ArrayFromAsyncIterableResolveContextSlots =
        Self::ARRAY_FROM_ASYNC_ITERABLE_RESOLVE_ITERATOR_SLOT + 1;
    pub const ARRAY_FROM_ASYNC_ITERABLE_RESOLVE_ERROR_SLOT: ArrayFromAsyncIterableResolveContextSlots =
        Self::ARRAY_FROM_ASYNC_ITERABLE_RESOLVE_NEXT_METHOD_SLOT + 1;
    pub const ARRAY_FROM_ASYNC_ITERABLE_RESOLVE_MAPFN_SLOT: ArrayFromAsyncIterableResolveContextSlots =
        Self::ARRAY_FROM_ASYNC_ITERABLE_RESOLVE_ERROR_SLOT + 1;
    pub const ARRAY_FROM_ASYNC_ITERABLE_RESOLVE_THIS_ARG_SLOT: ArrayFromAsyncIterableResolveContextSlots =
        Self::ARRAY_FROM_ASYNC_ITERABLE_RESOLVE_MAPFN_SLOT + 1;
    pub const ARRAY_FROM_ASYNC_ITERABLE_RESOLVE_LENGTH: ArrayFromAsyncIterableResolveContextSlots =
        Self::ARRAY_FROM_ASYNC_ITERABLE_RESOLVE_THIS_ARG_SLOT + 1;
}

pub type ArrayFromAsyncArrayLikeResolveContextSlots = u32;
impl ArrayBuiltins {
    pub const ARRAY_FROM_ASYNC_ARRAY_LIKE_RESOLVE_RESUME_STATE_STEP_SLOT: ArrayFromAsyncArrayLikeResolveContextSlots =
        ContextField::MIN_CONTEXT_SLOTS as u32;
    pub const ARRAY_FROM_ASYNC_ARRAY_LIKE_RESOLVE_RESUME_STATE_AWAITED_VALUE_SLOT:
        ArrayFromAsyncArrayLikeResolveContextSlots =
        Self::ARRAY_FROM_ASYNC_ARRAY_LIKE_RESOLVE_RESUME_STATE_STEP_SLOT + 1;
    pub const ARRAY_FROM_ASYNC_ARRAY_LIKE_RESOLVE_RESUME_STATE_LEN_SLOT: ArrayFromAsyncArrayLikeResolveContextSlots =
        Self::ARRAY_FROM_ASYNC_ARRAY_LIKE_RESOLVE_RESUME_STATE_AWAITED_VALUE_SLOT + 1;
    pub const ARRAY_FROM_ASYNC_ARRAY_LIKE_RESOLVE_RESUME_STATE_INDEX_SLOT: ArrayFromAsyncArrayLikeResolveContextSlots =
        Self::ARRAY_FROM_ASYNC_ARRAY_LIKE_RESOLVE_RESUME_STATE_LEN_SLOT + 1;
    pub const ARRAY_FROM_ASYNC_ARRAY_LIKE_RESOLVE_PROMISE_SLOT: ArrayFromAsyncArrayLikeResolveContextSlots =
        Self::ARRAY_FROM_ASYNC_ARRAY_LIKE_RESOLVE_RESUME_STATE_INDEX_SLOT + 1;
    pub const ARRAY_FROM_ASYNC_ARRAY_LIKE_RESOLVE_PROMISE_FUNCTION_SLOT: ArrayFromAsyncArrayLikeResolveContextSlots =
        Self::ARRAY_FROM_ASYNC_ARRAY_LIKE_RESOLVE_PROMISE_SLOT + 1;
    pub const ARRAY_FROM_ASYNC_ARRAY_LIKE_RESOLVE_ON_FULFILLED_FUNCTION_SLOT:
        ArrayFromAsyncArrayLikeResolveContextSlots =
        Self::ARRAY_FROM_ASYNC_ARRAY_LIKE_RESOLVE_PROMISE_FUNCTION_SLOT + 1;
    pub const ARRAY_FROM_ASYNC_ARRAY_LIKE_RESOLVE_ON_REJECTED_FUNCTION_SLOT:
        ArrayFromAsyncArrayLikeResolveContextSlots =
        Self::ARRAY_FROM_ASYNC_ARRAY_LIKE_RESOLVE_ON_FULFILLED_FUNCTION_SLOT + 1;
    pub const ARRAY_FROM_ASYNC_ARRAY_LIKE_RESOLVE_RESULT_ARRAY_SLOT: ArrayFromAsyncArrayLikeResolveContextSlots =
        Self::ARRAY_FROM_ASYNC_ARRAY_LIKE_RESOLVE_ON_REJECTED_FUNCTION_SLOT + 1;
    pub const ARRAY_FROM_ASYNC_ARRAY_LIKE_RESOLVE_ARRAY_LIKE_SLOT: ArrayFromAsyncArrayLikeResolveContextSlots =
        Self::ARRAY_FROM_ASYNC_ARRAY_LIKE_RESOLVE_RESULT_ARRAY_SLOT + 1;
    pub const ARRAY_FROM_ASYNC_ARRAY_LIKE_RESOLVE_ERROR_SLOT: ArrayFromAsyncArrayLikeResolveContextSlots =
        Self::ARRAY_FROM_ASYNC_ARRAY_LIKE_RESOLVE_ARRAY_LIKE_SLOT + 1;
    pub const ARRAY_FROM_ASYNC_ARRAY_LIKE_RESOLVE_MAPFN_SLOT: ArrayFromAsyncArrayLikeResolveContextSlots =
        Self::ARRAY_FROM_ASYNC_ARRAY_LIKE_RESOLVE_ERROR_SLOT + 1;
    pub const ARRAY_FROM_ASYNC_ARRAY_LIKE_RESOLVE_THIS_ARG_SLOT: ArrayFromAsyncArrayLikeResolveContextSlots =
        Self::ARRAY_FROM_ASYNC_ARRAY_LIKE_RESOLVE_MAPFN_SLOT + 1;
    pub const ARRAY_FROM_ASYNC_ARRAY_LIKE_RESOLVE_LENGTH: ArrayFromAsyncArrayLikeResolveContextSlots =
        Self::ARRAY_FROM_ASYNC_ARRAY_LIKE_RESOLVE_THIS_ARG_SLOT + 1;
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ArrayFromAsyncLabels {
    GetIteratorStep,
    CheckIteratorValueAndMapping,
    IteratorMapping,
    GetIteratorValueWithMapping,
    AddIteratorValueToTheArray,
    GetArrayLikeValue,
    CheckArrayLikeValueAndMapping,
    GetArrayLikeValueWithMapping,
    AddArrayLikeValueToTheArray,
    DoneAndResolvePromise,
    CloseAsyncIterator,
    RejectPromise,
}

#[cfg(feature = "builtins")]
impl ArrayBuiltinsAssembler {
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CodeStubAssembler::construct(self, state);
        self.m().callbackfn = TNode::<Object>::new();
        self.m().o = TNode::<JSReceiver>::new();
        self.m().this_arg = TNode::<JSAny>::new();
        self.m().len = TNode::<UintPtrT>::new();
        self.m().context = TNode::<Context>::new();
        self.m().receiver = TNode::<JSAny>::new();
        self.m().argc = TNode::<IntPtrT>::new();
        self.m().fast_typed_array_target = TNode::<BoolT>::new();
        self.m().name = Ptr::null();
        self.k.construct::<{ PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 }>(self.p().cast());
        self.a.construct::<{ PHI_MACHINE_REPRESENTATION_OF_JS_ANY as u8 }>(self.p().cast());
        self.fully_spec_compliant.construct_with_vars(
            self.p().cast(),
            initializer_list::of(&[self.k.p().cast(), self.a.p().cast()]),
            CodeAssemblerLabelType::NonDeferred,
        );
        self.m().source_elements_kind = ElementsKind::NO_ELEMENTS;
    }

    pub unsafe fn typed_array_map_result_generator(&self) {
        // 6. Let A be ? TypedArraySpeciesCreate(O, len).
        let original_array = cast!(self, self.o(), JSReceiver, JSTypedArray);
        let method_name = c"%TypedArray%.prototype.map".p();
        let a = self.base_torque_generated_exported_macros_assembler.TypedArraySpeciesCreateByLength(
            self.context(),
            method_name,
            original_array,
            self.len(),
            TypedArrayAccessMode::Write,
        );
        // TODO(v8:11111): Make storing fast when the elements kinds only differ
        // because of their RAB/GSABness.
        self.m().fast_typed_array_target = self.word32_equal_word32_t(
            TNode::from_t_node_int32_t(self.load_elements_kind(TNode::from_t_node_js_typed_array(original_array))),
            TNode::from_t_node_int32_t(self.load_elements_kind(TNode::from_t_node_js_typed_array(a))),
        );
        self.a.assign(TNode::<JSAny>::from_t_node_js_typed_array(a));
    }

    /// See https://tc39.es/ecma262/#sec-%typedarray%.prototype.map.
    pub unsafe fn typed_array_map_processor(&self, k_value: TNode<Object>, k: TNode<UintPtrT>) -> TNode<JSAny> {
        // 7c. Let mapped_value be ? Call(callbackfn, T, « kValue, k, O »).
        let k_number = self.change_uint_ptr_to_tagged(k);
        let mapped_value = self.call_js_any_with_3_args::<Object, Object, Number, JSReceiver>(
            self.context(),
            self.callbackfn(),
            self.this_arg(),
            k_value,
            k_number,
            self.o(),
        );
        rt::object!(fast = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(slow = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(done = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(bailout = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::Deferred));
        // 7d. Perform ? Set(A, Pk, mapped_value, true).
        // Since we know that A is a TypedArray, this always ends up in
        // https://tc39.es/ecma262/#sec-integer-indexed-exotic-objects-set-p-v-receiver
        // and then https://tc39.es/ecma262/#sec-integerindexedelementset .
        self.branch_integral_t(TNode::from_t_node(self.fast_typed_array_target), fast, slow, BranchHint::None);
        self.bind(fast);
        // https://tc39.es/ecma262/#sec-integerindexedelementset
        // 2. If arrayTypeName is "BigUint64Array" or "BigInt64Array", let
        // numValue be ? ToBigInt(v).
        // 3. Otherwise, let numValue be ? ToNumber(value).
        let num_value: TNode<Object> = if is_bigint_typed_array_elements_kind(self.source_elements_kind) {
            TNode::<Object>::from_t_node_bigint(self.to_bigint(self.context(), TNode::from_t_node_js_any(mapped_value)))
        } else {
            TNode::<Object>::from_t_node_number(
                self.to_number_inline(self.context(), TNode::from_t_node_js_any(mapped_value)),
            )
        };
        // TODO(v8:4153): Consider checking IsDetachedBuffer() and calling
        // TypedArrayBuiltinsAssembler::store_js_typed_array_element_from_numeric() here
        // instead to avoid converting k_number back to UintPtrT.

        // Using source_elements_kind (not "target elements kind") is correct here,
        // because the fast branch is taken only when the source and the target
        // elements kinds match.

        // This can bailout if ValidateArray with kWrite fails (i.e., on a detached,
        // out of bounds, or immutable buffer).
        self.emit_element_store(
            cast!(self, self.a(), JSAny, JSObject),
            TNode::from_t_node_number(k_number),
            num_value,
            self.source_elements_kind,
            KeyedAccessStoreMode::InBounds,
            bailout,
            self.context(),
            Ptr::null(),
        );
        self.goto(done);
        self.bind(slow);
        self.set_property_strict(
            self.context(),
            self.a(),
            TNode::from_t_node_number(k_number),
            TNode::from_t_node_js_any(mapped_value),
        );
        self.goto(done);
        self.bind(bailout);
        self.throw_type_error(
            self.context,
            MessageTemplate::TypedArrayValidateWriteErrorOperation,
            self.name,
            Ptr::null(),
        );
        self.bind(done);
        self.a()
    }

    pub unsafe fn return_from_builtin(&self, value: TNode<Object>) {
        if self.argc.to_node_ptr().is_null() {
            self.return_(value);
        } else {
            rt::local!(args = CodeStubArguments::construct(self.p().cast(), self.argc()));
            self.pop_and_return(args.get_length_with_receiver().to_node_ptr(), value.to_node_ptr());
        }
    }

    pub unsafe fn init_iterating_array_builtin_body(
        &self,
        context: TNode<Context>,
        receiver: TNode<JSAny>,
        callbackfn: TNode<Object>,
        this_arg: TNode<JSAny>,
        argc: TNode<IntPtrT>,
    ) {
        self.m().context = context;
        self.m().receiver = receiver;
        self.m().callbackfn = callbackfn;
        self.m().this_arg = this_arg;
        self.m().argc = argc;
    }

    pub unsafe fn generate_iterating_typed_array_builtin_body(
        &self,
        name: Ptr<i8>,
        generator: Ptr<function<*const __policy_storage, *mut Self>>,
        processor: Ptr<function_26>,
        direction: ForEachDirection,
    ) {
        self.m().name = name;
        // ValidateTypedArray: https://tc39.es/ecma262/#sec-validatetypedarray

        rt::object!(
            throw_not_typed_array = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::Deferred)
        );
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_js_any(self.receiver))),
            throw_not_typed_array,
            GotoHint::None,
        );
        let typed_array_map = self.load_map(cast!(self, self.receiver, JSAny, HeapObject));
        self.goto_if_not(
            TNode::from_t_node(self.is_js_typed_array_map(typed_array_map)),
            throw_not_typed_array,
            GotoHint::None,
        );
        let typed_array = cast!(self, self.receiver, JSAny, JSTypedArray);
        self.m().o = TNode::<JSReceiver>::from_t_node_js_typed_array(typed_array);
        rt::object!(throw_detached = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::Deferred));
        self.m().len = self.load_js_typed_array_length_and_validate(
            typed_array,
            TypedArrayAccessMode::Read,
            throw_detached,
            optional_3::from_nullopt_t(NULLOPT),
        );
        rt::object!(
            throw_not_callable = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            distinguish_types = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(self.callbackfn))),
            throw_not_callable,
            GotoHint::None,
        );
        self.branch_integral_t(
            TNode::from_t_node(self.is_callable_map(self.load_map(cast!(self, self.callbackfn, Object, HeapObject)))),
            distinguish_types,
            throw_not_callable,
            BranchHint::None,
        );
        self.bind(throw_not_typed_array);
        self.throw_type_error(self.context, MessageTemplate::NotTypedArray, Ptr::null(), Ptr::null());
        self.bind(throw_not_callable);
        self.throw_type_error_object(
            self.context,
            MessageTemplate::CalledNonCallable,
            optional_3::from_value_2(self.callbackfn),
            optional_3::from_nullopt_t(NULLOPT),
            optional_3::from_nullopt_t(NULLOPT),
        );
        self.bind(throw_detached);
        self.throw_type_error(self.context, MessageTemplate::TypedArrayValidateErrorOperation, self.name, Ptr::null());
        rt::object!(
            unexpected_instance_type =
                CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred)
        );
        self.bind(unexpected_instance_type);
        self.unreachable();
        rt::scoped!(vector<i32, allocator<i32>>, elements_kinds = vector::from_initializer_list(initializer_list::of(&[
            ElementsKind::UINT8_ELEMENTS as i32,
            ElementsKind::INT8_ELEMENTS as i32,
            ElementsKind::UINT16_ELEMENTS as i32,
            ElementsKind::INT16_ELEMENTS as i32,
            ElementsKind::UINT32_ELEMENTS as i32,
            ElementsKind::INT32_ELEMENTS as i32,
            ElementsKind::BIGUINT64_ELEMENTS as i32,
            ElementsKind::BIGINT64_ELEMENTS as i32,
            ElementsKind::UINT8_CLAMPED_ELEMENTS as i32,
            ElementsKind::FLOAT32_ELEMENTS as i32,
            ElementsKind::FLOAT64_ELEMENTS as i32,
            ElementsKind::FLOAT16_ELEMENTS as i32,
            ElementsKind::RAB_GSAB_UINT8_ELEMENTS as i32,
            ElementsKind::RAB_GSAB_INT8_ELEMENTS as i32,
            ElementsKind::RAB_GSAB_UINT16_ELEMENTS as i32,
            ElementsKind::RAB_GSAB_INT16_ELEMENTS as i32,
            ElementsKind::RAB_GSAB_UINT32_ELEMENTS as i32,
            ElementsKind::RAB_GSAB_INT32_ELEMENTS as i32,
            ElementsKind::RAB_GSAB_BIGUINT64_ELEMENTS as i32,
            ElementsKind::RAB_GSAB_BIGINT64_ELEMENTS as i32,
            ElementsKind::RAB_GSAB_UINT8_CLAMPED_ELEMENTS as i32,
            ElementsKind::RAB_GSAB_FLOAT32_ELEMENTS as i32,
            ElementsKind::RAB_GSAB_FLOAT64_ELEMENTS as i32,
            ElementsKind::RAB_GSAB_FLOAT16_ELEMENTS as i32,
        ])));
        rt::object!(labels = list::<CodeAssemblerLabel, allocator<CodeAssemblerLabel>>::construct());
        let mut i: usize = 0;
        while i < elements_kinds.size() {
            labels.emplace_back::<Ptr<Self>>(Ptr::to(&mut { self.p() }));
            i += 1;
        }
        rt::scoped!(
            vector<Ptr<CodeAssemblerLabel>, allocator<Ptr<CodeAssemblerLabel>>>,
            label_ptrs = vector::<Ptr<CodeAssemblerLabel>, allocator<Ptr<CodeAssemblerLabel>>>::new()
        );
        let begin = labels.begin_mut();
        let end = labels.end_mut();
        while ne(begin, end) {
            let label = begin.deref();
            label_ptrs.push_back_move(label);
            begin.inc();
        }
        self.bind(distinguish_types);
        generator.call(self.p());
        let array_buffer = self.load_js_array_buffer_view_buffer(TNode::from_t_node_js_typed_array(typed_array));
        let elements_kind = self.load_map_elements_kind(typed_array_map);
        self.switch_i32(
            elements_kind.to_node_ptr(),
            unexpected_instance_type,
            elements_kinds.data_mut(),
            label_ptrs.data_mut(),
            labels.size(),
        );
        let mut i: usize = 0;
        let it = labels.begin_mut();
        while ne(it, labels.end_mut()) {
            self.bind(it.deref());
            self.m().source_elements_kind = ElementsKind::from_raw(*elements_kinds.index_mut(i) as u8);
            self.visit_all_typed_array_elements(array_buffer, processor, direction, typed_array);
            self.return_from_builtin(TNode::from_t_node_js_any(self.a.value()));
            i = i.wrapping_add(1);
            it.inc();
        }
    }

    pub unsafe fn visit_all_typed_array_elements(
        &self,
        array_buffer: TNode<JSArrayBuffer>,
        processor: Ptr<function_26>,
        direction: ForEachDirection,
        typed_array: TNode<JSTypedArray>,
    ) {
        let list = CodeAssemblerVariableList::with_list(
            initializer_list::of(&[self.a.p().cast(), self.k.p().cast()]),
            self.zone(),
        );
        let mut start = self.uint_ptr_constant(0);
        let mut end = self.len;
        let mut advance_mode = IndexAdvanceMode::Post;
        let mut incr: i32 = 1;
        if matches!(direction, ForEachDirection::Reverse) {
            swap_mut(start.p(), end.p());
            advance_mode = IndexAdvanceMode::Pre;
            incr = -1;
        }
        self.k.assign(start);
        // TODO(v8:11111): Only RAB-backed TAs need special handling here since the
        // backing store can shrink mid-iteration. This implementation has an
        // overzealous check for GSAB-backed length-tracking TAs. Then again, the
        // non-RAB/GSAB code also has an overzealous detached check for SABs.
        let mut effective_elements_kind = self.source_elements_kind;
        let is_rab_gsab = is_rab_gsab_typed_array_elements_kind(effective_elements_kind);
        if is_rab_gsab {
            effective_elements_kind = get_corresponding_non_rab_gsab_elements_kind(effective_elements_kind);
        }
        self.build_fast_loop_code_assembler_variable_list::<UintPtrT, { PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 }>(list.p(), start, end, Ptr::to(&mut rt::scoped::<function<*const __policy_storage, *mut TNode<UintPtrT>>>(rt::function!({
            let effective_elements_kind = effective_elements_kind.p();
            move |index: *mut TNode<UintPtrT>| {
                let index = *index;
                rt::object!(TypedCodeAssemblerVariable<Object>, value = TypedCodeAssemblerVariable::<Object>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(self.p().cast()));
                rt::object!(detached = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::Deferred));
                rt::object!(process = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
                if is_rab_gsab {
                    // If `index` is out of bounds, Get returns undefined.
                    self.check_is_valid_integer_index(typed_array, index, detached);
                } else {
                    self.goto_if(TNode::from_t_node(self.base_torque_generated_exported_macros_assembler.IsDetachedBuffer(array_buffer)), detached, GotoHint::None);
                }
                let data_ptr = self.load_js_typed_array_data_ptr(typed_array);
                value.assign(TNode::<Object>::from_t_node_numeric(self.load_fixed_typed_array_element_as_tagged(data_ptr, index, *effective_elements_kind)));
                self.goto(process);
                self.bind(detached);
                value.assign(TNode::<Object>::from_t_node_undefined_read_only(self.undefined_constant()));
                self.goto(process);
                self.bind(process);
                self.k.assign(index);
                self.a.assign(processor.call_object(self.p(), value.value(), index));
            }
        })).0), incr, CodeStubAssembler::NO_LOOP_UNROLLING, advance_mode);
    }

    /// Returns a new array with the elements of {first} and then those of
    /// {second}. Jumps to {bailout} if they are many, or if that takes more than
    /// to copy them.
    pub unsafe fn concat_fast_js_arrays(
        &self,
        context: TNode<Context>,
        first: TNode<JSArray>,
        second: TNode<JSArray>,
        bailout: Ptr<CodeAssemblerLabel>,
    ) -> TNode<JSArray> {
        // The bits of a fast elements kind say what the array can have: holes,
        // objects, doubles. So those of both arrays together are the kind of the
        // result, see ElementsAccessor::concat(). Objects beside doubles would need
        // HeapNumbers for these.
        const { assert!(ElementsKind::PACKED_SMI_ELEMENTS as i32 == 0 && ElementsKind::HOLEY_SMI_ELEMENTS as i32 == 1) };
        const { assert!(ElementsKind::PACKED_ELEMENTS as i32 == 2 && ElementsKind::HOLEY_ELEMENTS as i32 == 3) };
        const {
            assert!(ElementsKind::PACKED_DOUBLE_ELEMENTS as i32 == 4 && ElementsKind::HOLEY_DOUBLE_ELEMENTS as i32 == 5)
        };
        let first_kind = self.load_elements_kind(TNode::from_t_node_js_array(first));
        let second_kind = self.load_elements_kind(TNode::from_t_node_js_array(second));
        let kind = self.word32_or(first_kind, second_kind);
        self.goto_if(
            TNode::from_t_node(self.int32_greater_than(
                TNode::from_t_node_int32_t(kind),
                TNode::from_t_node_int32_t(self.int32_constant(ElementsKind::HOLEY_DOUBLE_ELEMENTS as i32)),
            )),
            bailout,
            GotoHint::None,
        );
        let first_length = self.load_fast_js_array_length(first);
        let second_length = self.load_fast_js_array_length(second);
        let length = self.smi_add(first_length, second_length);
        self.goto_if(
            TNode::from_t_node(self.smi_above(length, self.smi_constant_i32(JSArray::MAX_COPY_ELEMENTS))),
            bailout,
            GotoHint::None,
        );
        let first_count = self.positive_smi_untag(first_length);
        let second_count = self.positive_smi_untag(second_length);
        let capacity = self.positive_smi_untag(length);
        let map = self.load_js_array_elements_map(kind, self.load_native_context(context));
        rt::object!(
            TypedCodeAssemblerVariable<JSArray>,
            var_result = TypedCodeAssemblerVariable::<JSArray>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_ARRAY as u8 },
            >(self.p().cast())
        );
        rt::object!(if_double = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(done = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        self.goto_if(TNode::from_t_node(self.is_double_elements_kind_int32_t(kind)), if_double, GotoHint::None);
        {
            let pair { first: result, second: mut elements } = self
                .allocate_uninitialized_js_array_with_elements_folded(
                    ElementsKind::HOLEY_ELEMENTS,
                    map,
                    length,
                    optional_3::from_nullopt_t(NULLOPT),
                    capacity,
                    bailout,
                    JSArray::HEADER_SIZE,
                );
            let copy = move |from: TNode<JSArray>, count: TNode<IntPtrT>, to_index: TNode<IntPtrT>| {
                let delta = self.times_tagged_size(to_index);
                self.build_fast_array_for_each_int_ptr_t(
                    TNode::from_t_node_fixed_array_base(self.load_elements(TNode::from_t_node_js_array(from))),
                    ElementsKind::HOLEY_ELEMENTS,
                    self.int_ptr_constant(0),
                    count,
                    Ptr::to(
                        &mut rt::scoped::<function_34>(rt::function!(
                            move |from_elements: *mut TNode<HeapObject>, offset: *mut TNode<IntPtrT>| {
                                let from_elements = *from_elements;
                                let offset = *offset;
                                // {elements} is new, and no collection has seen it.
                                self.unsafe_store_no_write_barrier_with_value(
                                    MachineRepresentation::Tagged,
                                    elements.to_node_ptr(),
                                    self.int_ptr_add(offset, delta).to_node_ptr(),
                                    self.load_with_offset::<UnionHeapObject, MachineTypeOfUnion<UnionHeapObject>>(
                                        from_elements.to_node_ptr(),
                                        TNode::from_t_node_int_ptr_t(offset),
                                    )
                                    .to_node_ptr(),
                                );
                            }
                        ))
                        .0,
                    ),
                    StrongAlias::new(false),
                    ForEachDirection::Forward,
                );
            };
            copy(first, first_count, self.int_ptr_constant(0));
            copy(second, second_count, first_count);
            var_result.assign(result);
            self.goto(done);
        }
        self.bind(if_double);
        {
            let pair { first: result, second: mut elements } = self
                .allocate_uninitialized_js_array_with_elements_folded(
                    ElementsKind::HOLEY_DOUBLE_ELEMENTS,
                    map,
                    length,
                    optional_3::from_nullopt_t(NULLOPT),
                    capacity,
                    bailout,
                    JSArray::HEADER_SIZE,
                );
            let elements = elements.p();
            let copy = move |from: TNode<JSArray>,
                             from_kind: TNode<Int32T>,
                             count: TNode<IntPtrT>,
                             to_index: TNode<IntPtrT>| {
                rt::object!(
                    if_smi = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred)
                );
                rt::object!(
                    copied = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred)
                );
                let from_elements = self.load_elements(TNode::from_t_node_js_array(from));
                // An empty array of doubles has the empty FixedArray.
                self.goto_if(
                    TNode::from_t_node(self.int_ptr_equal(
                        TNode::from_t_node_int_ptr_t(count),
                        TNode::from_t_node_int_ptr_t(self.int_ptr_constant(0)),
                    )),
                    copied,
                    GotoHint::None,
                );
                self.goto_if_not(
                    TNode::from_t_node(self.is_double_elements_kind_int32_t(from_kind)),
                    if_smi,
                    GotoHint::None,
                );
                self.copy_elements(
                    ElementsKind::HOLEY_DOUBLE_ELEMENTS,
                    *elements,
                    to_index,
                    from_elements,
                    self.int_ptr_constant(0),
                    count,
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
                self.goto(copied);
                self.bind(if_smi);
                self.build_fast_loop(
                    self.int_ptr_constant(0),
                    count,
                    Ptr::to(
                        &mut rt::scoped::<function<*const __policy_storage, *mut TNode<IntPtrT>>>(rt::function!(
                            move |index: *mut TNode<IntPtrT>| {
                                let index = *index;
                                rt::object!(
                                    if_hole = CodeAssemblerLabel::construct(
                                        self.p().cast(),
                                        CodeAssemblerLabelType::NonDeferred
                                    )
                                );
                                rt::object!(
                                    next = CodeAssemblerLabel::construct(
                                        self.p().cast(),
                                        CodeAssemblerLabelType::NonDeferred
                                    )
                                );
                                let element = self.unsafe_load_fixed_array_element(
                                    cast!(self, from_elements, FixedArrayBase, FixedArray),
                                    index,
                                    0,
                                );
                                let offset = self.element_offset_from_index::<IntPtrT>(
                                    self.int_ptr_add(to_index, index),
                                    ElementsKind::HOLEY_DOUBLE_ELEMENTS,
                                    (FixedArrayBase::HEADER_SIZE as i32).wrapping_sub(HEAP_OBJECT_TAG),
                                );
                                self.goto_if(
                                    TNode::from_t_node(self.tagged_equal(
                                        TNode::from_t_node_object(element),
                                        TNode::from_t_node_the_hole_read_only(self.the_hole_constant()),
                                        SourceLocation::current(source_location {
                                            __ptr: SOURCE_LOCATION_IMPL_1027_VALUE.p(),
                                        }),
                                    )),
                                    if_hole,
                                    GotoHint::None,
                                );
                                self.store_no_write_barrier_with_value(
                                    MachineRepresentation::Float64,
                                    elements.to_node_ptr(),
                                    offset.to_node_ptr(),
                                    self.smi_to_float64(cast!(self, element, Object, Smi)).to_node_ptr(),
                                );
                                self.goto(next);
                                self.bind(if_hole);
                                self.store_double_hole(TNode::from_t_node_fixed_array_base(*elements), offset);
                                self.goto(next);
                                self.bind(next);
                            }
                        ))
                        .0,
                    ),
                    1,
                    StrongAlias::new(false),
                    IndexAdvanceMode::Post,
                );
                self.goto(copied);
                self.bind(copied);
            };
            copy(first, first_kind, first_count, self.int_ptr_constant(0));
            copy(second, second_kind, second_count, first_count);
            var_result.assign(result);
            self.goto(done);
        }
        self.bind(done);
        var_result.value()
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayPrototypePopAssembler {
    pub base: CodeStubAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(ArrayPrototypePopAssembler, base: CodeStubAssembler);

#[cfg(feature = "builtins")]
impl ArrayPrototypePopAssembler {
    pub unsafe fn generate_array_prototype_pop_impl(&self) {
        let argc = self
            .unchecked_parameter(BuiltinArrayIncludesInterfaceDescriptorParameterIndices_69::JSActualArgumentsCount);
        let context = self.parameter(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_69::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_346_VALUE.p() }),
        );
        rt::local!(args = CodeStubArguments::construct_int32_t(self.p().cast(), argc));
        let receiver = TNode::<Object>::from_t_node_js_any(args.get_receiver());
        rt::object!(
            runtime = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            fast = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        // Only pop in this stub if
        // 1) the array has fast elements
        // 2) the length is writable,
        // 3) the elements backing store isn't copy-on-write,
        // 4) we aren't supposed to shrink the backing store.

        // 1) Check that the array has fast elements.
        self.base_torque_generated_exported_macros_assembler.BranchIfFastJSArray(receiver, context, fast, runtime);
        self.bind(fast);
        {
            let array_receiver = cast!(self, receiver, Object, JSArray);
            let length = self.load_and_untag_to_word32_object_field(
                TNode::from_t_node_js_array(array_receiver),
                offset_of!(JSArray, length) as i32,
            );
            rt::object!(
                pop_and_return_undefined =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                return_undefined =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                fast_elements =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            // 2) Ensure that the length is writable.
            self.base_torque_generated_exported_macros_assembler.EnsureArrayLengthWritable(
                context,
                self.load_map(TNode::from_t_node_js_array(array_receiver)),
                runtime,
            );
            self.goto_if(
                TNode::from_t_node(self.word32_equal_word32_t(
                    TNode::from_t_node_int32_t(length),
                    TNode::from_t_node_int32_t(self.int32_constant(0)),
                )),
                return_undefined,
                GotoHint::None,
            );
            // 3) Check that the elements backing store isn't copy-on-write.
            let elements = self.load_elements(TNode::from_t_node_js_array(array_receiver));
            self.goto_if(
                TNode::from_t_node(self.tagged_equal(
                    TNode::from_t_node_map(self.load_map(TNode::from_t_node_fixed_array_base(elements))),
                    TNode::from_t_node_map_read_only(self.fixed_cow_array_map_constant()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_65_VALUE.p() }),
                )),
                runtime,
                GotoHint::None,
            );
            let new_length = self.int32_sub(length, self.int32_constant(1));
            // 4) Check that we're not supposed to shrink the backing store, as
            //    implemented in elements.cc:ElementsAccessorBase::SetLengthImpl. The
            //    backing store that the first push makes, with one element more than
            //    MIN_ADDED_ELEMENTS_CAPACITY, stays also when the array gets empty. The
            //    next push would only make it again.
            let capacity = self.load_fixed_array_base_length_as_uint32(elements);
            self.goto_if(
                TNode::from_t_node(self.int32_less_than(
                    TNode::from_t_node_int32_t(self.int32_add(
                        self.int32_add(new_length, new_length),
                        self.int32_constant((JSObject::MIN_ADDED_ELEMENTS_CAPACITY + 1) as i32),
                    )),
                    TNode::from_t_node_uint32_t(capacity),
                )),
                runtime,
                GotoHint::None,
            );
            let new_length_intptr = self.change_positive_int32_to_int_ptr(new_length);
            self.store_object_field_no_write_barrier_i32::<Smi, { MachineRepresentationOf::<Smi>::VALUE as u8 }>(
                TNode::from_t_node_js_array(array_receiver),
                offset_of!(JSArray, length) as i32,
                self.smi_tag(new_length_intptr),
            );
            let elements_kind = self.load_elements_kind(TNode::from_t_node_js_array(array_receiver));
            self.goto_if(
                TNode::from_t_node(self.int32_less_than_or_equal(
                    TNode::from_t_node_int32_t(elements_kind),
                    TNode::from_t_node_int32_t(self.int32_constant(ElementsKind::TERMINAL_FAST_ELEMENTS_KIND as i32)),
                )),
                fast_elements,
                GotoHint::None,
            );
            let elements_known_double_array = self.reinterpret_cast::<FixedDoubleArray>(elements.to_node_ptr());
            let value = self.load_fixed_double_array_element(
                elements_known_double_array,
                new_length_intptr,
                pop_and_return_undefined,
                return_undefined,
                MachineType::Float64(),
            );
            self.store_fixed_double_array_hole(elements_known_double_array, new_length_intptr);
            args.pop_and_return(TNode::from_t_node_heap_number(self.allocate_heap_number_with_value(value)));
            self.bind(pop_and_return_undefined);
            self.store_fixed_double_array_hole(elements_known_double_array, new_length_intptr);
            self.goto(return_undefined);
            self.bind(fast_elements);
            let elements_known_fixed_array = cast!(self, elements, FixedArrayBase, FixedArray);
            let value = self.load_fixed_array_element_t_node::<IntPtrT>(
                elements_known_fixed_array,
                new_length_intptr,
                0,
                CheckBounds::Always,
            );
            self.store_fixed_array_element_t_node_object::<IntPtrT>(
                elements_known_fixed_array,
                new_length_intptr,
                TNode::from_t_node_the_hole_read_only(self.the_hole_constant()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
                0,
                CheckBounds::Always,
            );
            self.goto_if(
                TNode::from_t_node(self.tagged_equal(
                    TNode::from_t_node_object(value),
                    TNode::from_t_node_the_hole_read_only(self.the_hole_constant()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_225_VALUE.p() }),
                )),
                return_undefined,
                GotoHint::None,
            );
            args.pop_and_return(cast!(self, value, Object, JSAny));
            self.bind(return_undefined);
            args.pop_and_return(TNode::from_t_node_undefined_read_only(self.undefined_constant()));
        }
        self.bind(runtime);
        // We are not using Parameter(Descriptor::JSTarget) and loading the value
        // from the current frame here in order to reduce register pressure on the
        // fast path.
        let target = self.base_torque_generated_exported_macros_assembler.LoadTargetFromFrame();
        self.tail_call_js_builtin(
            builtin::ArrayPop,
            TNode::from_t_node_context(context),
            TNode::from_t_node_js_function(target),
            TNode::from_t_node_undefined_read_only(self.undefined_constant()),
            argc,
            self.invalid_dispatch_handle_constant(),
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArrayPrototypePop(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ArrayPrototypePopAssembler::construct(state));
        state.set_initial_debug_information(
            c"ArrayPrototypePop".p(),
            c"../../src/builtins/builtins-array-gen.cc".p(),
            376,
        );
        assembler.emit_builtin_prolog(builtin::ArrayPrototypePop);
        assembler.generate_array_prototype_pop_impl();
    }
}

#[cfg(feature = "builtins")]
impl ArrayPrototypePopAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArrayPrototypePopAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayPrototypePopAssembler) { ArrayPrototypePopAssembler::destroy(&*this) }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayPrototypePushAssembler {
    pub base: CodeStubAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(ArrayPrototypePushAssembler, base: CodeStubAssembler);

#[cfg(feature = "builtins")]
impl ArrayPrototypePushAssembler {
    pub unsafe fn generate_array_prototype_push_impl(&self) {
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            arg_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            default_label = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                arg_index.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            smi_transition =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            object_push_pre =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            object_push = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                arg_index.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            double_push = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                arg_index.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            double_transition =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            holey_double_push = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                arg_index.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            holey_double_transition =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            runtime = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        let argc = self
            .unchecked_parameter(BuiltinArrayIncludesInterfaceDescriptorParameterIndices_70::JSActualArgumentsCount);
        let context = self.parameter(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_70::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_66_VALUE.p() }),
        );
        rt::local!(args = CodeStubArguments::construct_int32_t(self.p().cast(), argc));
        let receiver = TNode::<Object>::from_t_node_js_any(args.get_receiver());
        rt::object!(
            fast = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.base_torque_generated_exported_macros_assembler.BranchIfFastJSArray(receiver, context, fast, runtime);
        self.bind(fast);
        let array_receiver = cast!(self, receiver, Object, JSArray);
        arg_index.assign(self.int_ptr_constant(0));
        let kind =
            self.ensure_array_pushable(context, self.load_map(TNode::from_t_node_js_array(array_receiver)), runtime);
        self.goto_if(
            TNode::from_t_node(self.is_elements_kind_greater_than(kind, ElementsKind::HOLEY_SMI_ELEMENTS)),
            object_push_pre,
            GotoHint::None,
        );
        let new_length = self.build_append_js_array_code_stub_arguments(
            ElementsKind::PACKED_SMI_ELEMENTS,
            array_receiver,
            args,
            arg_index,
            smi_transition,
        );
        args.pop_and_return(TNode::from_t_node_smi(new_length));
        // If the argument is not a smi, then use a heavyweight set_property to
        // transition the array for only the single next element. If the argument is
        // a smi, the failure is due to some other reason and we should fall back on
        // the most generic implementation for the rest of the array.
        self.bind(smi_transition);
        let arg = TNode::<Object>::from_t_node_js_any(args.at_index(arg_index.value()));
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(arg))),
            default_label,
            GotoHint::None,
        );
        let length = self.base_torque_generated_exported_macros_assembler.LoadJSArrayLength(array_receiver);
        // TODO(danno): Use the keyed_store_generic stub here when possible,
        // calling into the runtime to do the elements transition is overkill.
        self.set_property_strict(
            context,
            TNode::from_t_node_js_array(array_receiver),
            TNode::from_t_node_number(length),
            arg,
        );
        self.increment::<IntPtrT>(arg_index, 1);
        // The runtime set_property call could have converted the array to dictionary
        // mode, which must be detected to abort the fast-path.
        let elements_kind = self.load_elements_kind(TNode::from_t_node_js_array(array_receiver));
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_int32_t(elements_kind),
                TNode::from_t_node_int32_t(self.int32_constant(ElementsKind::DICTIONARY_ELEMENTS as i32)),
            )),
            default_label,
            GotoHint::None,
        );
        self.goto_if_not_number_or_undefined(arg, object_push);
        self.branch_integral_t(
            TNode::from_t_node(self.is_elements_kind_greater_than(elements_kind, ElementsKind::PACKED_DOUBLE_ELEMENTS)),
            holey_double_push,
            double_push,
            BranchHint::None,
        );
        self.bind(object_push_pre);
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_int32_t(kind),
                TNode::from_t_node_int32_t(self.int32_constant(ElementsKind::HOLEY_DOUBLE_ELEMENTS as i32)),
            )),
            holey_double_push,
            GotoHint::None,
        );
        self.branch_integral_t(
            TNode::from_t_node(self.is_elements_kind_greater_than(kind, ElementsKind::HOLEY_ELEMENTS)),
            double_push,
            object_push,
            BranchHint::None,
        );
        self.bind(object_push);
        let new_length = self.build_append_js_array_code_stub_arguments(
            ElementsKind::PACKED_ELEMENTS,
            array_receiver,
            args,
            arg_index,
            default_label,
        );
        args.pop_and_return(TNode::from_t_node_smi(new_length));
        self.bind(double_push);
        let new_length = self.build_append_js_array_code_stub_arguments(
            ElementsKind::PACKED_DOUBLE_ELEMENTS,
            array_receiver,
            args,
            arg_index,
            double_transition,
        );
        args.pop_and_return(TNode::from_t_node_smi(new_length));
        // If the argument is not a double, then use a heavyweight set_property to
        // transition the array for only the single next element. If the argument is
        // a double, the failure is due to some other reason and we should fall back
        // on the most generic implementation for the rest of the array.
        self.bind(double_transition);
        let arg = TNode::<Object>::from_t_node_js_any(args.at_index(arg_index.value()));
        self.goto_if_number(arg, default_label);
        let length = self.base_torque_generated_exported_macros_assembler.LoadJSArrayLength(array_receiver);
        // TODO(danno): Use the keyed_store_generic stub here when possible,
        // calling into the runtime to do the elements transition is overkill.
        self.set_property_strict(
            context,
            TNode::from_t_node_js_array(array_receiver),
            TNode::from_t_node_number(length),
            arg,
        );
        self.increment::<IntPtrT>(arg_index, 1);
        // The runtime set_property call could have converted the array to dictionary
        // mode, which must be detected to abort the fast-path.
        let elements_kind = self.load_elements_kind(TNode::from_t_node_js_array(array_receiver));
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_int32_t(elements_kind),
                TNode::from_t_node_int32_t(self.int32_constant(ElementsKind::DICTIONARY_ELEMENTS as i32)),
            )),
            default_label,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_int32_t(elements_kind),
                TNode::from_t_node_int32_t(self.int32_constant(ElementsKind::HOLEY_DOUBLE_ELEMENTS as i32)),
            )),
            holey_double_push,
            GotoHint::None,
        );
        self.goto(object_push);
        self.bind(holey_double_push);
        let new_length = self.build_append_js_array_code_stub_arguments(
            ElementsKind::HOLEY_DOUBLE_ELEMENTS,
            array_receiver,
            args,
            arg_index,
            holey_double_transition,
        );
        args.pop_and_return(TNode::from_t_node_smi(new_length));
        // If the argument is not a double, then use a heavyweight set_property to
        // transition the array for only the single next element. If the argument is
        // a double, the failure is due to some other reason and we should fall back
        // on the most generic implementation for the rest of the array.
        self.bind(holey_double_transition);
        let arg = TNode::<Object>::from_t_node_js_any(args.at_index(arg_index.value()));
        self.goto_if_number_or_undefined(arg, default_label);
        let length = self.base_torque_generated_exported_macros_assembler.LoadJSArrayLength(array_receiver);
        // TODO(danno): Use the keyed_store_generic stub here when possible,
        // calling into the runtime to do the elements transition is overkill.
        self.set_property_strict(
            context,
            TNode::from_t_node_js_array(array_receiver),
            TNode::from_t_node_number(length),
            arg,
        );
        self.increment::<IntPtrT>(arg_index, 1);
        // The runtime set_property call could have converted the array to dictionary
        // mode, which must be detected to abort the fast-path.
        let elements_kind = self.load_elements_kind(TNode::from_t_node_js_array(array_receiver));
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_int32_t(elements_kind),
                TNode::from_t_node_int32_t(self.int32_constant(ElementsKind::DICTIONARY_ELEMENTS as i32)),
            )),
            default_label,
            GotoHint::None,
        );
        self.goto(object_push);
        // Fallback that stores un-processed arguments using the full, heavyweight
        // set_property machinery.
        self.bind(default_label);
        {
            rt::object!(
                function<*const __policy_storage, *mut TNode<JSAny>>,
                t = function::<*const __policy_storage, *mut TNode<JSAny>>::construct::<
                    GenerateArrayPrototypePushImplClosure,
                >(GenerateArrayPrototypePushImplClosure {
                    this_: self.p(),
                    array_receiver,
                    context
                })
            );
            args.for_each(t, arg_index.value(), TNode::new());
        }
        args.pop_and_return(TNode::from_t_node_number(
            self.base_torque_generated_exported_macros_assembler.LoadJSArrayLength(array_receiver),
        ));
        self.bind(runtime);
        // We are not using Parameter(Descriptor::JSTarget) and loading the value
        // from the current frame here in order to reduce register pressure on the
        // fast path.
        let target = self.base_torque_generated_exported_macros_assembler.LoadTargetFromFrame();
        self.tail_call_js_builtin(
            builtin::ArrayPush,
            TNode::from_t_node_context(context),
            TNode::from_t_node_js_function(target),
            TNode::from_t_node_undefined_read_only(self.undefined_constant()),
            argc,
            self.invalid_dispatch_handle_constant(),
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArrayPrototypePush(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ArrayPrototypePushAssembler::construct(state));
        state.set_initial_debug_information(
            c"ArrayPrototypePush".p(),
            c"../../src/builtins/builtins-array-gen.cc".p(),
            488,
        );
        assembler.emit_builtin_prolog(builtin::ArrayPrototypePush);
        assembler.generate_array_prototype_push_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateArrayPrototypePushImplClosure {
    pub this_: Ptr<ArrayPrototypePushAssembler>,
    pub array_receiver: TNode<JSArray>,
    pub context: TNode<Context>,
}

#[cfg(feature = "builtins")]
impl GenerateArrayPrototypePushImplClosure {
    #[inline]
    pub unsafe fn call(&self, arg: TNode<Object>) {
        let length = self.this_.base_torque_generated_exported_macros_assembler.LoadJSArrayLength(self.array_receiver);
        self.this_.set_property_strict(
            self.context,
            TNode::from_t_node_js_array(self.array_receiver),
            TNode::from_t_node_number(length),
            arg,
        );
    }
}

#[cfg(feature = "builtins")]
impl ArrayPrototypePushAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArrayPrototypePushAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayPrototypePushAssembler) { ArrayPrototypePushAssembler::destroy(&*this) }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ExtractFastJSArray(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ExtractFastJSArrayAssembler::construct(state));
        state.set_initial_debug_information(
            c"ExtractFastJSArray".p(),
            c"../../src/builtins/builtins-array-gen.cc".p(),
            662,
        );
        assembler.emit_builtin_prolog(builtin::ExtractFastJSArray);
        assembler.generate_extract_fast_js_array_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExtractFastJSArrayAssembler {
    pub base: ArrayBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(ExtractFastJSArrayAssembler, base: ArrayBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl ExtractFastJSArrayAssembler {
    pub unsafe fn generate_extract_fast_js_array_impl(&self) {
        let context = self.parameter::<Context>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_18::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2022_VALUE.p() }),
        );
        let array = self.parameter::<JSArray>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_18::Source,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_328_VALUE.p() }),
        );
        let begin = self.smi_to_b_int(self.parameter::<Smi>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_18::Begin,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1347_VALUE.p() }),
        ));
        let count = self.smi_to_b_int(self.parameter::<Smi>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_18::Count,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1586_VALUE.p() }),
        ));
        self.return_(TNode::from_t_node_js_array(self.extract_fast_js_array(context, array, begin, count)));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ArrayBuiltinsAssembler::destroy(self); }
}

pub trait Parameter<T>: Sized {
    unsafe fn parameter(&self, value: i32, loc: SourceLocation) -> TNode<T>;
}

#[cfg(feature = "builtins")]
impl ExtractFastJSArrayAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { ArrayBuiltinsAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_18,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(self, index as i32, loc)
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ExtractFastJSArrayAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExtractFastJSArrayAssembler) { ExtractFastJSArrayAssembler::destroy(&*this) }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn CloneFastJSArray(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = CloneFastJSArrayAssembler::construct(state));
        state.set_initial_debug_information(
            c"CloneFastJSArray".p(),
            c"../../src/builtins/builtins-array-gen.cc".p(),
            673,
        );
        assembler.emit_builtin_prolog(builtin::CloneFastJSArray);
        assembler.generate_clone_fast_js_array_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CloneFastJSArrayAssembler {
    pub base: ArrayBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(CloneFastJSArrayAssembler, base: ArrayBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl CloneFastJSArrayAssembler {
    pub unsafe fn generate_clone_fast_js_array_impl(&self) {
        let context = self.parameter::<Context>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_57::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_233_VALUE.p() }),
        );
        let array = self.parameter::<JSArray>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_57::Source,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1836_VALUE.p() }),
        );
        self.return_(TNode::from_t_node_js_array(self.clone_fast_js_array(
            context,
            array,
            optional_3::from_nullopt_t(NULLOPT),
            HoleConversionMode::DontConvert,
        )));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ArrayBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { ArrayBuiltinsAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_57,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for CloneFastJSArrayAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CloneFastJSArrayAssembler) { CloneFastJSArrayAssembler::destroy(&*this) }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    /// This builtin copies the backing store of fast arrays, while converting any
    /// holes to undefined.
    /// - If there are no holes in the source, its ElementsKind will be preserved. In
    /// that case, this builtin should perform as fast as clone_fast_js_array. (In fact,
    /// for fast packed arrays, the behavior is equivalent to clone_fast_js_array.)
    /// - If there are holes in the source, the ElementsKind of the "copy" will be
    /// PACKED_ELEMENTS (such that undefined can be stored).
    #[cfg(feature = "builtins")]
    pub unsafe fn CloneFastJSArrayFillingHoles(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // This builtin copies the backing store of fast arrays, while converting any
        // holes to undefined.
        // - If there are no holes in the source, its ElementsKind will be preserved. In
        // that case, this builtin should perform as fast as clone_fast_js_array. (In fact,
        // for fast packed arrays, the behavior is equivalent to clone_fast_js_array.)
        // - If there are holes in the source, the ElementsKind of the "copy" will be
        // PACKED_ELEMENTS (such that undefined can be stored).
        rt::object!(assembler = CloneFastJSArrayFillingHolesAssembler::construct(state));
        state.set_initial_debug_information(
            c"CloneFastJSArrayFillingHoles".p(),
            c"../../src/builtins/builtins-array-gen.cc".p(),
            692,
        );
        assembler.emit_builtin_prolog(builtin::CloneFastJSArrayFillingHoles);
        assembler.generate_clone_fast_js_array_filling_holes_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CloneFastJSArrayFillingHolesAssembler {
    pub base: ArrayBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(CloneFastJSArrayFillingHolesAssembler, base: ArrayBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl CloneFastJSArrayFillingHolesAssembler {
    pub unsafe fn generate_clone_fast_js_array_filling_holes_impl(&self) {
        let context = self.parameter::<Context>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_58::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1443_VALUE.p() }),
        );
        let array = self.parameter::<JSArray>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_58::Source,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_798_VALUE.p() }),
        );
        self.return_(TNode::from_t_node_js_array(self.clone_fast_js_array(
            context,
            array,
            optional_3::from_nullopt_t(NULLOPT),
            HoleConversionMode::ConvertToUndefined,
        )));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ArrayBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        ArrayBuiltinsAssembler::construct(self, state);
        // This builtin copies the backing store of fast arrays, while converting any
        // holes to undefined.
        // - If there are no holes in the source, its ElementsKind will be preserved. In
        // that case, this builtin should perform as fast as clone_fast_js_array. (In fact,
        // for fast packed arrays, the behavior is equivalent to clone_fast_js_array.)
        // - If there are holes in the source, the ElementsKind of the "copy" will be
        // PACKED_ELEMENTS (such that undefined can be stored).
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_58,
        loc: SourceLocation,
    ) -> TNode<T> {
        // This builtin copies the backing store of fast arrays, while converting any
        // holes to undefined.
        // - If there are no holes in the source, its ElementsKind will be preserved. In
        // that case, this builtin should perform as fast as clone_fast_js_array. (In fact,
        // for fast packed arrays, the behavior is equivalent to clone_fast_js_array.)
        // - If there are holes in the source, the ElementsKind of the "copy" will be
        // PACKED_ELEMENTS (such that undefined can be stored).
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for CloneFastJSArrayFillingHolesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CloneFastJSArrayFillingHolesAssembler) {
        CloneFastJSArrayFillingHolesAssembler::destroy(&*this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn TypedArrayPrototypeMap(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = TypedArrayPrototypeMapAssembler::construct(state));
        state.set_initial_debug_information(
            c"TypedArrayPrototypeMap".p(),
            c"../../src/builtins/builtins-array-gen.cc".p(),
            766,
        );
        assembler.emit_builtin_prolog(builtin::TypedArrayPrototypeMap);
        assembler.generate_typed_array_prototype_map_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArrayPrototypeMapAssembler {
    pub base: ArrayBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(TypedArrayPrototypeMapAssembler, base: ArrayBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl TypedArrayPrototypeMapAssembler {
    pub unsafe fn generate_typed_array_prototype_map_impl(&self) {
        let argc =
            self.change_int32_to_int_ptr(TNode::from_t_node_int32_t(self.unchecked_parameter(
                BuiltinArrayIncludesInterfaceDescriptorParameterIndices_124::JSActualArgumentsCount,
            )));
        rt::local!(args = CodeStubArguments::construct(self.p().cast(), argc));
        let context = self.parameter(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_124::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1370_VALUE.p() }),
        );
        let receiver = args.get_receiver();
        let callbackfn = args.get_optional_argument_value_i32(0);
        let this_arg = args.get_optional_argument_value_i32(1);
        self.init_iterating_array_builtin_body(
            context,
            receiver,
            TNode::from_t_node_js_any(callbackfn),
            this_arg,
            argc,
        );
        rt::object!(
            function<*const __policy_storage, *mut ArrayBuiltinsAssembler>,
            t = function::<*const __policy_storage, *mut ArrayBuiltinsAssembler>::construct::<rt::MemberFn>(
                rt::MemberFn::new(
                    ArrayBuiltinsAssembler::typed_array_map_result_generator_plain
                        as unsafe fn(*mut ArrayBuiltinsAssembler)
                )
            )
        );
        rt::object!(
            function_26,
            t_2 = function_26::construct::<rt::MemberFn>(rt::MemberFn::new(
                ArrayBuiltinsAssembler::typed_array_map_processor_plain
                    as unsafe fn(*mut ArrayBuiltinsAssembler, usize, usize) -> TNode<JSAny>
            ))
        );
        self.generate_iterating_typed_array_builtin_body(
            c"%TypedArray%.prototype.map".p(),
            t,
            t_2,
            ForEachDirection::Forward,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { ArrayBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { ArrayBuiltinsAssembler::construct(self, state); }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for TypedArrayPrototypeMapAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypedArrayPrototypeMapAssembler) { TypedArrayPrototypeMapAssembler::destroy(&*this) }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayIncludesIndexofAssembler {
    pub base: CodeStubAssembler,
    /// Use SIMD code for arrays larger than kSIMDThreshold (in builtins that have
    /// SIMD implementations).
    pub simd_threshold: i32,
    // For now, we can vectorize if:
    //   - SSE3/AVX are present (x86/x64). Note that if __AVX__ is defined, then
    //     __SSE3__ will be as well, so we just check __SSE3__.
    //   - Neon is present and the architecture is 64-bit (because Neon on 32-bit
    //     architecture lacks some instructions).
    pub can_vectorize: bool,
}

#[cfg(feature = "builtins")]
rt::derives!(ArrayIncludesIndexofAssembler, base: CodeStubAssembler);

#[cfg(feature = "builtins")]
impl ArrayIncludesIndexofAssembler {
    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[cfg(feature = "builtins")]
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SearchVariant {
    Includes,
    IndexOf,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SimpleElementKind {
    SmiOrHole,
    Any,
}

#[cfg(feature = "builtins")]
impl ArrayIncludesIndexofAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CodeStubAssembler::construct(self, state);
        self.m().simd_threshold = 48;
        self.m().can_vectorize = true;
    }

    #[inline]
    pub unsafe fn return_if_empty(&self, length: TNode<Smi>, value: TNode<Object>) {
        rt::object!(
            done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if(TNode::from_t_node(self.smi_greater_than(length, self.smi_constant_i32(0))), done, GotoHint::None);
        self.return_(value);
        self.bind(done);
    }

    pub unsafe fn generate(&self, variant: SearchVariant, argc: TNode<IntPtrT>, context: TNode<Context>) {
        let search_element_arg: i32 = 0;
        let from_index_arg: i32 = 1;
        rt::local!(args = CodeStubArguments::construct(self.p().cast(), argc));
        let receiver = TNode::<Object>::from_t_node_js_any(args.get_receiver());
        let search_element =
            TNode::<Object>::from_t_node_js_any(args.get_optional_argument_value_i32(search_element_arg));
        let intptr_zero = self.int_ptr_constant(0);
        rt::object!(
            init_index =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            return_not_found =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            call_runtime =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        // Take slow path if not a JSArray, if retrieving elements requires
        // traversing prototype, or if access checks are required.
        self.base_torque_generated_exported_macros_assembler.BranchIfFastJSArrayForRead(
            receiver,
            context,
            init_index,
            call_runtime,
        );
        self.bind(init_index);
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            index_var = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(intptr_zero, self.base_code_assembler.p())
        );
        let array = cast!(self, receiver, Object, JSArray);
        // JSArray length is always a positive Smi for fast arrays.
        let array_length = self.load_fast_js_array_length(array);
        let array_length_untagged = self.positive_smi_untag(array_length);
        {
            // Initialize fromIndex.
            rt::object!(
                is_smi =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                is_nonsmi =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            // If no fromIndex was passed, default to 0.
            self.goto_if(
                TNode::from_t_node(self.int_ptr_less_than_or_equal(
                    TNode::from_t_node_int_ptr_t(args.get_length_without_receiver()),
                    TNode::from_t_node_int_ptr_t(self.int_ptr_constant(from_index_arg as isize)),
                )),
                done,
                GotoHint::None,
            );
            let start_from = TNode::<Object>::from_t_node_js_any(args.at_index_i32(from_index_arg));
            // Handle Smis and undefined here and everything else in runtime.
            // We must be very careful with side effects from the to_integer conversion,
            // as the side effects might render previously checked assumptions about
            // the receiver being a fast JSArray and its length invalid.
            self.branch_integral_t(
                TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(start_from))),
                is_smi,
                is_nonsmi,
                BranchHint::None,
            );
            self.bind(is_nonsmi);
            self.goto_if_not(
                TNode::from_t_node(self.is_undefined(
                    start_from,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_834_VALUE.p() }),
                )),
                call_runtime,
                GotoHint::None,
            );
            self.goto(done);
            self.bind(is_smi);
            let intptr_start_from = self.smi_untag(cast!(self, start_from, Object, Smi));
            index_var.assign(intptr_start_from);
            self.goto_if(
                TNode::from_t_node(self.int_ptr_greater_than_or_equal(
                    TNode::from_t_node_int_ptr_t(index_var.value()),
                    TNode::from_t_node_int_ptr_t(intptr_zero),
                )),
                done,
                GotoHint::None,
            );
            // The fromIndex is negative: add it to the array's length.
            index_var.assign(self.int_ptr_add(array_length_untagged, index_var.value()));
            // Clamp negative results at zero.
            self.goto_if(
                TNode::from_t_node(self.int_ptr_greater_than_or_equal(
                    TNode::from_t_node_int_ptr_t(index_var.value()),
                    TNode::from_t_node_int_ptr_t(intptr_zero),
                )),
                done,
                GotoHint::None,
            );
            index_var.assign(intptr_zero);
            self.goto(done);
            self.bind(done);
        }
        // Fail early if startIndex >= array.length.
        self.goto_if(
            TNode::from_t_node(self.int_ptr_greater_than_or_equal(
                TNode::from_t_node_int_ptr_t(index_var.value()),
                TNode::from_t_node_int_ptr_t(array_length_untagged),
            )),
            return_not_found,
            GotoHint::None,
        );
        rt::object!(
            if_smi = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_smiorobjects =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_packed_doubles =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_holey_doubles =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let elements_kind = self.load_elements_kind(TNode::from_t_node_js_array(array));
        let elements = self.load_elements(TNode::from_t_node_js_array(array));
        const { assert!(ElementsKind::PACKED_SMI_ELEMENTS as i32 == 0) };
        const { assert!(ElementsKind::HOLEY_SMI_ELEMENTS as i32 == 1) };
        const { assert!(ElementsKind::PACKED_ELEMENTS as i32 == 2) };
        const { assert!(ElementsKind::HOLEY_ELEMENTS as i32 == 3) };
        self.goto_if(
            TNode::from_t_node(
                self.is_elements_kind_less_than_or_equal(elements_kind, ElementsKind::HOLEY_SMI_ELEMENTS),
            ),
            if_smi,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.is_elements_kind_less_than_or_equal(elements_kind, ElementsKind::HOLEY_ELEMENTS)),
            if_smiorobjects,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(
                self.elements_kind_equal(
                    elements_kind,
                    self.int32_constant(ElementsKind::PACKED_DOUBLE_ELEMENTS as i32),
                ),
            ),
            if_packed_doubles,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(
                self.elements_kind_equal(
                    elements_kind,
                    self.int32_constant(ElementsKind::HOLEY_DOUBLE_ELEMENTS as i32),
                ),
            ),
            if_holey_doubles,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.is_elements_kind_less_than_or_equal(
                elements_kind,
                ElementsKind::LAST_ANY_NONEXTENSIBLE_ELEMENTS_KIND,
            )),
            if_smiorobjects,
            GotoHint::None,
        );
        self.goto(return_not_found);
        self.bind(if_smi);
        let builtin: Builtin = if matches!(variant, SearchVariant::Includes) {
            builtin::ArrayIncludesSmi
        } else {
            builtin::ArrayIndexOfSmi
        };
        let result = self.call_builtin_with_4_args::<JSAny, FixedArrayBase, Object, Smi, Smi>(
            builtin,
            TNode::from_t_node_context(context),
            elements,
            search_element,
            array_length,
            self.smi_tag(index_var.value()),
        );
        args.pop_and_return(result);
        self.bind(if_smiorobjects);
        let builtin: Builtin = if matches!(variant, SearchVariant::Includes) {
            builtin::ArrayIncludesSmiOrObject
        } else {
            builtin::ArrayIndexOfSmiOrObject
        };
        let result = self.call_builtin_with_4_args::<JSAny, FixedArrayBase, Object, Smi, Smi>(
            builtin,
            TNode::from_t_node_context(context),
            elements,
            search_element,
            array_length,
            self.smi_tag(index_var.value()),
        );
        args.pop_and_return(result);
        self.bind(if_packed_doubles);
        let builtin: Builtin = if matches!(variant, SearchVariant::Includes) {
            builtin::ArrayIncludesPackedDoubles
        } else {
            builtin::ArrayIndexOfPackedDoubles
        };
        let result = self.call_builtin_with_4_args::<JSAny, FixedArrayBase, Object, Smi, Smi>(
            builtin,
            TNode::from_t_node_context(context),
            elements,
            search_element,
            array_length,
            self.smi_tag(index_var.value()),
        );
        args.pop_and_return(result);
        self.bind(if_holey_doubles);
        let builtin: Builtin = if matches!(variant, SearchVariant::Includes) {
            builtin::ArrayIncludesHoleyDoubles
        } else {
            builtin::ArrayIndexOfHoleyDoubles
        };
        let result = self.call_builtin_with_4_args::<JSAny, FixedArrayBase, Object, Smi, Smi>(
            builtin,
            TNode::from_t_node_context(context),
            elements,
            search_element,
            array_length,
            self.smi_tag(index_var.value()),
        );
        args.pop_and_return(result);
        self.bind(return_not_found);
        if matches!(variant, SearchVariant::Includes) {
            args.pop_and_return(TNode::from_t_node_false_read_only(self.false_constant()));
        } else {
            args.pop_and_return(TNode::from_t_node_number(self.number_constant(-1.0)));
        }
        self.bind(call_runtime);
        let start_from = TNode::<Object>::from_t_node_js_any(args.get_optional_argument_value_i32(from_index_arg));
        let function: FunctionId = if matches!(variant, SearchVariant::Includes) {
            FunctionId::ArrayIncludes_Slow
        } else {
            FunctionId::ArrayIndexOf
        };
        args.pop_and_return(self.call_runtime_object_object::<JSAny, JSArray>(
            function,
            TNode::from_t_node_context(context),
            array,
            search_element,
            start_from,
        ));
    }

    pub unsafe fn generate_smi_or_object(
        &self,
        variant: SearchVariant,
        context: TNode<Context>,
        elements: TNode<FixedArray>,
        search_element: TNode<Object>,
        array_length: TNode<Smi>,
        from_index: TNode<Smi>,
        array_kind: SimpleElementKind,
    ) {
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            index_var = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(self.smi_untag(from_index), self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<Float64T>,
            search_num = TypedCodeAssemblerVariable::<Float64T>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_FLOAT64_T as u8 },
            >(self.base_code_assembler.p())
        );
        let array_length_untagged = self.positive_smi_untag(array_length);
        rt::object!(
            ident_loop = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                index_var.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            heap_num_loop = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                search_num.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            string_loop =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            bigint_loop = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                index_var.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            undef_loop = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                index_var.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            not_smi = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            not_heap_num =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            return_found =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            return_not_found =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if_not(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(search_element))),
            not_smi,
            GotoHint::None,
        );
        search_num.assign(self.smi_to_float64(self.unchecked_cast_t_node::<Smi, Object>(search_element)));
        self.goto(heap_num_loop);
        self.bind(not_smi);
        let ho_search_element = self.unchecked_cast_t_node::<HeapObject, Object>(search_element);
        if matches!(variant, SearchVariant::Includes) {
            self.goto_if(
                TNode::from_t_node(self.is_undefined(
                    TNode::from_t_node_heap_object(ho_search_element),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_821_VALUE.p() }),
                )),
                undef_loop,
                GotoHint::None,
            );
        }
        let map = self.load_map(ho_search_element);
        self.goto_if_not(
            TNode::from_t_node(self.is_heap_number_map(
                TNode::from_t_node_map(map),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2033_VALUE.p() }),
            )),
            not_heap_num,
            GotoHint::None,
        );
        search_num.assign(self.load_heap_number_value(TNode::from_t_node_heap_number(
            self.unchecked_cast_t_node::<HeapNumber, HeapObject>(ho_search_element),
        )));
        self.goto(heap_num_loop);
        self.bind(not_heap_num);
        let search_type = self.load_map_instance_type(map);
        self.goto_if(
            TNode::from_t_node(self.is_string_instance_type(TNode::from_t_node_uint16_t(search_type))),
            string_loop,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.is_bigint_instance_type(TNode::from_t_node_uint16_t(search_type))),
            bigint_loop,
            GotoHint::None,
        );
        // Use unique_int32_constant instead of BoolConstant here in order to ensure
        // that the graph structure does not depend on the value of the predicate
        // (BoolConstant uses cached nodes).
        self.goto_if_not(
            TNode::from_t_node_int32_t(self.unique_int32_constant(self.can_vectorize as i32)),
            ident_loop,
            GotoHint::None,
        );
        {
            rt::object!(
                simd_call =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.branch_integral_t(
                TNode::from_t_node(self.uint_ptr_less_than(
                    TNode::from_t_node_int_ptr_t(array_length_untagged),
                    TNode::from_t_node_int_ptr_t(self.int_ptr_constant(self.simd_threshold as isize)),
                )),
                ident_loop,
                simd_call,
                BranchHint::None,
            );
            self.bind(simd_call);
            let simd_function = self.external_constant(ExternalReference::array_indexof_includes_smi_or_object());
            let result = self.unchecked_cast::<IntPtrT>(
                self.call_c_function_with_4_cargs::<FixedArray, IntPtrT, IntPtrT, Object>(
                    simd_function.to_node_ptr(),
                    optional_3::from_value(MachineType::UintPtr()),
                    make_pair::<MachineType, Ptr<TNode<FixedArray>>, _, _, MachineType, TNode<FixedArray>>(
                        MachineType::TaggedPointer(),
                        elements,
                    ),
                    make_pair::<MachineType, Ptr<TNode<IntPtrT>>, _, _, MachineType, TNode<IntPtrT>>(
                        MachineType::UintPtr(),
                        array_length_untagged,
                    ),
                    make_pair::<MachineType, TNode<IntPtrT>, _, _, MachineType, TNode<IntPtrT>>(
                        MachineType::UintPtr(),
                        index_var.value(),
                    ),
                    make_pair::<MachineType, Ptr<TNode<Object>>, _, _, MachineType, TNode<Object>>(
                        MachineType::TaggedPointer(),
                        search_element,
                    ),
                ),
            );
            index_var.assign(self.reinterpret_cast::<IntPtrT>(result.to_node_ptr()));
            self.branch_integral_t(
                TNode::from_t_node(self.int_ptr_less_than(
                    TNode::from_t_node_int_ptr_t(index_var.value()),
                    TNode::from_t_node_int_ptr_t(self.int_ptr_constant(0)),
                )),
                return_not_found,
                return_found,
                BranchHint::None,
            );
        }
        self.bind(ident_loop);
        self.goto_if_not(
            TNode::from_t_node(self.uint_ptr_less_than(
                TNode::from_t_node_int_ptr_t(index_var.value()),
                TNode::from_t_node_int_ptr_t(array_length_untagged),
            )),
            return_not_found,
            GotoHint::None,
        );
        let element_k = self.unsafe_load_fixed_array_element(elements, index_var.value(), 0);
        self.goto_if(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_object(element_k),
                TNode::from_t_node_object(search_element),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1872_VALUE.p() }),
            )),
            return_found,
            GotoHint::None,
        );
        self.increment::<IntPtrT>(index_var, 1);
        self.goto(ident_loop);
        if matches!(variant, SearchVariant::Includes) {
            self.bind(undef_loop);
            self.goto_if_not(
                TNode::from_t_node(self.uint_ptr_less_than(
                    TNode::from_t_node_int_ptr_t(index_var.value()),
                    TNode::from_t_node_int_ptr_t(array_length_untagged),
                )),
                return_not_found,
                GotoHint::None,
            );
            let element_k = self.unsafe_load_fixed_array_element(elements, index_var.value(), 0);
            self.goto_if(
                TNode::from_t_node(self.is_the_hole(
                    element_k,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_313_VALUE.p() }),
                )),
                return_found,
                GotoHint::None,
            );
            self.goto_if(
                TNode::from_t_node(self.is_undefined(
                    element_k,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2006_VALUE.p() }),
                )),
                return_found,
                GotoHint::None,
            );
            self.increment::<IntPtrT>(index_var, 1);
            self.goto(undef_loop);
        }
        self.bind(heap_num_loop);
        {
            rt::object!(
                nan_loop = CodeAssemblerLabel::construct_with_merged_variable(
                    self.base_code_assembler.p(),
                    index_var.cast(),
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                not_nan_loop = CodeAssemblerLabel::construct_with_merged_variable(
                    self.base_code_assembler.p(),
                    index_var.cast(),
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            let nan_handling: Ptr<CodeAssemblerLabel> =
                if matches!(variant, SearchVariant::Includes) { nan_loop } else { return_not_found };
            self.goto_if_not(
                TNode::from_t_node(self.float64_equal(search_num.value(), search_num.value())),
                nan_handling,
                GotoHint::None,
            );
            // Use unique_int32_constant instead of BoolConstant here in order to ensure
            // that the graph structure does not depend on the value of the predicate
            // (BoolConstant uses cached nodes).
            self.goto_if_not(
                TNode::from_t_node_int32_t(self.unique_int32_constant(
                    (self.can_vectorize && matches!(array_kind, SimpleElementKind::SmiOrHole)) as i32,
                )),
                not_nan_loop,
                GotoHint::None,
            );
            {
                rt::object!(
                    smi_check = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                rt::object!(
                    simd_call = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                self.branch_integral_t(
                    TNode::from_t_node(self.uint_ptr_less_than(
                        TNode::from_t_node_int_ptr_t(array_length_untagged),
                        TNode::from_t_node_int_ptr_t(self.int_ptr_constant(self.simd_threshold as isize)),
                    )),
                    not_nan_loop,
                    smi_check,
                    BranchHint::None,
                );
                self.bind(smi_check);
                self.branch_integral_t(
                    TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(search_element))),
                    simd_call,
                    not_nan_loop,
                    BranchHint::None,
                );
                self.bind(simd_call);
                let simd_function = self.external_constant(ExternalReference::array_indexof_includes_smi_or_object());
                let result = self.unchecked_cast::<IntPtrT>(
                    self.call_c_function_with_4_cargs::<FixedArray, IntPtrT, IntPtrT, Object>(
                        simd_function.to_node_ptr(),
                        optional_3::from_value(MachineType::UintPtr()),
                        make_pair::<MachineType, Ptr<TNode<FixedArray>>, _, _, MachineType, TNode<FixedArray>>(
                            MachineType::TaggedPointer(),
                            elements,
                        ),
                        make_pair::<MachineType, Ptr<TNode<IntPtrT>>, _, _, MachineType, TNode<IntPtrT>>(
                            MachineType::UintPtr(),
                            array_length_untagged,
                        ),
                        make_pair::<MachineType, TNode<IntPtrT>, _, _, MachineType, TNode<IntPtrT>>(
                            MachineType::UintPtr(),
                            index_var.value(),
                        ),
                        make_pair::<MachineType, Ptr<TNode<Object>>, _, _, MachineType, TNode<Object>>(
                            MachineType::TaggedPointer(),
                            search_element,
                        ),
                    ),
                );
                index_var.assign(self.reinterpret_cast::<IntPtrT>(result.to_node_ptr()));
                self.branch_integral_t(
                    TNode::from_t_node(self.int_ptr_less_than(
                        TNode::from_t_node_int_ptr_t(index_var.value()),
                        TNode::from_t_node_int_ptr_t(self.int_ptr_constant(0)),
                    )),
                    return_not_found,
                    return_found,
                    BranchHint::None,
                );
            }
            self.bind(not_nan_loop);
            {
                rt::object!(
                    continue_loop = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                rt::object!(
                    element_k_not_smi = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                self.goto_if_not(
                    TNode::from_t_node(self.uint_ptr_less_than(
                        TNode::from_t_node_int_ptr_t(index_var.value()),
                        TNode::from_t_node_int_ptr_t(array_length_untagged),
                    )),
                    return_not_found,
                    GotoHint::None,
                );
                let element_k = self.unsafe_load_fixed_array_element(elements, index_var.value(), 0);
                self.goto_if_not(
                    TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(element_k))),
                    element_k_not_smi,
                    GotoHint::None,
                );
                self.branch_integral_t(
                    TNode::from_t_node(
                        self.float64_equal(
                            search_num.value(),
                            self.smi_to_float64(cast!(self, element_k, Object, Smi)),
                        ),
                    ),
                    return_found,
                    continue_loop,
                    BranchHint::None,
                );
                self.bind(element_k_not_smi);
                let ho_element_k = self.unchecked_cast_t_node::<HeapObject, Object>(element_k);
                self.goto_if_not(
                    TNode::from_t_node(self.base_torque_generated_exported_macros_assembler.IsHeapNumber(ho_element_k)),
                    continue_loop,
                    GotoHint::None,
                );
                self.branch_integral_t(
                    TNode::from_t_node(
                        self.float64_equal(search_num.value(), self.load_heap_number_value(ho_element_k)),
                    ),
                    return_found,
                    continue_loop,
                    BranchHint::None,
                );
                self.bind(continue_loop);
                self.increment::<IntPtrT>(index_var, 1);
                self.goto(not_nan_loop);
            }
            // Array.p.includes uses same_value_zero comparisons, where NaN == NaN.
            if matches!(variant, SearchVariant::Includes) {
                self.bind(nan_loop);
                rt::object!(
                    continue_loop = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                self.goto_if_not(
                    TNode::from_t_node(self.uint_ptr_less_than(
                        TNode::from_t_node_int_ptr_t(index_var.value()),
                        TNode::from_t_node_int_ptr_t(array_length_untagged),
                    )),
                    return_not_found,
                    GotoHint::None,
                );
                let element_k = self.unsafe_load_fixed_array_element(elements, index_var.value(), 0);
                self.goto_if(
                    TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(element_k))),
                    continue_loop,
                    GotoHint::None,
                );
                let ho_element_k = self.unchecked_cast_t_node::<HeapObject, Object>(element_k);
                self.goto_if_not(
                    TNode::from_t_node(self.base_torque_generated_exported_macros_assembler.IsHeapNumber(ho_element_k)),
                    continue_loop,
                    GotoHint::None,
                );
                self.branch_if_float64_is_nan(self.load_heap_number_value(ho_element_k), return_found, continue_loop);
                self.bind(continue_loop);
                self.increment::<IntPtrT>(index_var, 1);
                self.goto(nan_loop);
            }
        }
        self.bind(string_loop);
        {
            let search_element_string = cast!(self, search_element, Object, String);
            rt::object!(
                continue_loop =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                next_iteration = CodeAssemblerLabel::construct_with_merged_variable(
                    self.base_code_assembler.p(),
                    index_var.cast(),
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                slow_compare =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                runtime = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            let search_length = self.load_string_length_as_word(search_element_string);
            self.goto(next_iteration);
            self.bind(next_iteration);
            self.goto_if_not(
                TNode::from_t_node(self.uint_ptr_less_than(
                    TNode::from_t_node_int_ptr_t(index_var.value()),
                    TNode::from_t_node_int_ptr_t(array_length_untagged),
                )),
                return_not_found,
                GotoHint::None,
            );
            let element_k = self.unsafe_load_fixed_array_element(elements, index_var.value(), 0);
            self.goto_if(
                TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(element_k))),
                continue_loop,
                GotoHint::None,
            );
            let ho_element_k = self.unchecked_cast_t_node::<HeapObject, Object>(element_k);
            self.goto_if(
                TNode::from_t_node(self.tagged_equal(
                    TNode::from_t_node_string(search_element_string),
                    TNode::from_t_node_heap_object(ho_element_k),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_244_VALUE.p() }),
                )),
                return_found,
                GotoHint::None,
            );
            let element_k_type = self.load_instance_type(ho_element_k);
            self.goto_if_not(
                TNode::from_t_node(self.is_string_instance_type(TNode::from_t_node_uint16_t(element_k_type))),
                continue_loop,
                GotoHint::None,
            );
            let string_element_k = self.unchecked_cast_t_node::<String, HeapObject>(ho_element_k);
            self.branch_integral_t(
                TNode::from_t_node(self.int_ptr_equal(
                    TNode::from_t_node_int_ptr_t(search_length),
                    TNode::from_t_node_int_ptr_t(self.load_string_length_as_word(string_element_k)),
                )),
                slow_compare,
                continue_loop,
                BranchHint::None,
            );
            self.bind(slow_compare);
            rt::object!(string_asm = StringBuiltinsAssembler::construct(self.state()));
            string_asm.string_equal_core(
                search_element_string,
                TNode::from_t_node_uint16_t(search_type),
                string_element_k,
                TNode::from_t_node_uint16_t(element_k_type),
                search_length,
                return_found,
                continue_loop,
                runtime,
            );
            self.bind(runtime);
            let result = self.call_runtime_object_t_node::<Object, String>(
                FunctionId::StringEqual,
                TNode::from_t_node_context(context),
                search_element_string,
                element_k,
            );
            self.branch_integral_t(
                TNode::from_t_node(self.tagged_equal(
                    TNode::from_t_node_object(result),
                    TNode::from_t_node_true_read_only(self.true_constant()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1914_VALUE.p() }),
                )),
                return_found,
                continue_loop,
                BranchHint::None,
            );
            self.bind(continue_loop);
            self.increment::<IntPtrT>(index_var, 1);
            self.goto(next_iteration);
        }
        self.bind(bigint_loop);
        {
            self.goto_if_not(
                TNode::from_t_node(self.uint_ptr_less_than(
                    TNode::from_t_node_int_ptr_t(index_var.value()),
                    TNode::from_t_node_int_ptr_t(array_length_untagged),
                )),
                return_not_found,
                GotoHint::None,
            );
            let element_k = self.unsafe_load_fixed_array_element(elements, index_var.value(), 0);
            rt::object!(
                continue_loop =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto_if(
                TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(element_k))),
                continue_loop,
                GotoHint::None,
            );
            let ho_element_k = self.unchecked_cast_t_node::<HeapObject, Object>(element_k);
            self.goto_if(
                TNode::from_t_node(self.is_the_hole(
                    TNode::from_t_node_heap_object(ho_element_k),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_891_VALUE.p() }),
                )),
                continue_loop,
                GotoHint::None,
            );
            self.goto_if_not(TNode::from_t_node(self.is_bigint(ho_element_k)), continue_loop, GotoHint::None);
            let result = self.call_runtime_with_2_args::<Object>(
                FunctionId::BigIntEqualToBigInt,
                TNode::from_t_node_context(context),
                search_element,
                element_k,
            );
            self.branch_integral_t(
                TNode::from_t_node(self.tagged_equal(
                    TNode::from_t_node_object(result),
                    TNode::from_t_node_true_read_only(self.true_constant()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1598_VALUE.p() }),
                )),
                return_found,
                continue_loop,
                BranchHint::None,
            );
            self.bind(continue_loop);
            self.increment::<IntPtrT>(index_var, 1);
            self.goto(bigint_loop);
        }
        self.bind(return_found);
        if matches!(variant, SearchVariant::Includes) {
            self.return_(TNode::from_t_node_true_read_only(self.true_constant()));
        } else {
            self.return_(TNode::from_t_node_smi(self.smi_tag(index_var.value())));
        }
        self.bind(return_not_found);
        if matches!(variant, SearchVariant::Includes) {
            self.return_(TNode::from_t_node_false_read_only(self.false_constant()));
        } else {
            self.return_(TNode::from_t_node_number(self.number_constant(-1.0)));
        }
    }

    pub unsafe fn generate_packed_doubles(
        &self,
        variant: SearchVariant,
        elements: TNode<FixedDoubleArray>,
        search_element: TNode<Object>,
        array_length: TNode<Smi>,
        from_index: TNode<Smi>,
    ) {
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            index_var = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(self.smi_untag(from_index), self.base_code_assembler.p())
        );
        let array_length_untagged = self.positive_smi_untag(array_length);
        rt::object!(
            nan_loop = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                index_var.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            not_nan_case =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            not_nan_loop = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                index_var.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            hole_loop = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                index_var.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            search_notnan =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            return_found =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            return_not_found =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            TypedCodeAssemblerVariable<Float64T>,
            search_num = TypedCodeAssemblerVariable::<Float64T>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_FLOAT64_T as u8 },
            >(self.base_code_assembler.p())
        );
        search_num.assign(self.float64_constant(0.0));
        self.goto_if_not(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(search_element))),
            search_notnan,
            GotoHint::None,
        );
        search_num.assign(self.smi_to_float64(cast!(self, search_element, Object, Smi)));
        self.goto(not_nan_case);
        self.bind(search_notnan);
        self.goto_if_not(
            TNode::from_t_node(self.base_torque_generated_exported_macros_assembler.IsHeapNumber(cast!(
                self,
                search_element,
                Object,
                HeapObject
            ))),
            return_not_found,
            GotoHint::None,
        );
        search_num.assign(self.load_heap_number_value(cast!(self, search_element, Object, HeapObject)));
        let nan_handling: Ptr<CodeAssemblerLabel> =
            if matches!(variant, SearchVariant::Includes) { nan_loop } else { return_not_found };
        self.branch_if_float64_is_nan(search_num.value(), nan_handling, not_nan_case);
        self.bind(not_nan_case);
        // Use unique_int32_constant instead of BoolConstant here in order to ensure
        // that the graph structure does not depend on the value of the predicate
        // (BoolConstant uses cached nodes).
        self.goto_if_not(
            TNode::from_t_node_int32_t(self.unique_int32_constant(self.can_vectorize as i32)),
            not_nan_loop,
            GotoHint::None,
        );
        {
            rt::object!(
                simd_call =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.branch_integral_t(
                TNode::from_t_node(self.uint_ptr_less_than(
                    TNode::from_t_node_int_ptr_t(array_length_untagged),
                    TNode::from_t_node_int_ptr_t(self.int_ptr_constant(self.simd_threshold as isize)),
                )),
                not_nan_loop,
                simd_call,
                BranchHint::None,
            );
            self.bind(simd_call);
            let simd_function = self.external_constant(ExternalReference::array_indexof_includes_double());
            let result = self.unchecked_cast::<IntPtrT>(
                self.call_c_function_with_4_cargs::<FixedDoubleArray, IntPtrT, IntPtrT, Object>(
                    simd_function.to_node_ptr(),
                    optional_3::from_value(MachineType::UintPtr()),
                    make_pair::<MachineType, Ptr<TNode<FixedDoubleArray>>, _, _, MachineType, TNode<FixedDoubleArray>>(
                        MachineType::TaggedPointer(),
                        elements,
                    ),
                    make_pair::<MachineType, Ptr<TNode<IntPtrT>>, _, _, MachineType, TNode<IntPtrT>>(
                        MachineType::UintPtr(),
                        array_length_untagged,
                    ),
                    make_pair::<MachineType, TNode<IntPtrT>, _, _, MachineType, TNode<IntPtrT>>(
                        MachineType::UintPtr(),
                        index_var.value(),
                    ),
                    make_pair::<MachineType, Ptr<TNode<Object>>, _, _, MachineType, TNode<Object>>(
                        MachineType::TaggedPointer(),
                        search_element,
                    ),
                ),
            );
            index_var.assign(self.reinterpret_cast::<IntPtrT>(result.to_node_ptr()));
            self.branch_integral_t(
                TNode::from_t_node(self.int_ptr_less_than(
                    TNode::from_t_node_int_ptr_t(index_var.value()),
                    TNode::from_t_node_int_ptr_t(self.int_ptr_constant(0)),
                )),
                return_not_found,
                return_found,
                BranchHint::None,
            );
        }
        self.bind(not_nan_loop);
        {
            rt::object!(
                continue_loop =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto_if_not(
                TNode::from_t_node(self.uint_ptr_less_than(
                    TNode::from_t_node_int_ptr_t(index_var.value()),
                    TNode::from_t_node_int_ptr_t(array_length_untagged),
                )),
                return_not_found,
                GotoHint::None,
            );
            let element_k = self.load_fixed_double_array_element(
                elements,
                index_var.value(),
                Ptr::null(),
                Ptr::null(),
                MachineType::Float64(),
            );
            self.branch_integral_t(
                TNode::from_t_node(self.float64_equal(element_k, search_num.value())),
                return_found,
                continue_loop,
                BranchHint::None,
            );
            self.bind(continue_loop);
            self.increment::<IntPtrT>(index_var, 1);
            self.goto(not_nan_loop);
        }
        // Array.p.includes uses same_value_zero comparisons, where NaN == NaN.
        if matches!(variant, SearchVariant::Includes) {
            self.bind(nan_loop);
            rt::object!(
                continue_loop =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto_if_not(
                TNode::from_t_node(self.uint_ptr_less_than(
                    TNode::from_t_node_int_ptr_t(index_var.value()),
                    TNode::from_t_node_int_ptr_t(array_length_untagged),
                )),
                return_not_found,
                GotoHint::None,
            );
            let element_k = self.load_fixed_double_array_element(
                elements,
                index_var.value(),
                Ptr::null(),
                Ptr::null(),
                MachineType::Float64(),
            );
            self.branch_if_float64_is_nan(element_k, return_found, continue_loop);
            self.bind(continue_loop);
            self.increment::<IntPtrT>(index_var, 1);
            self.goto(nan_loop);
        }
        self.bind(return_found);
        if matches!(variant, SearchVariant::Includes) {
            self.return_(TNode::from_t_node_true_read_only(self.true_constant()));
        } else {
            self.return_(TNode::from_t_node_smi(self.smi_tag(index_var.value())));
        }
        self.bind(return_not_found);
        if matches!(variant, SearchVariant::Includes) {
            self.return_(TNode::from_t_node_false_read_only(self.false_constant()));
        } else {
            self.return_(TNode::from_t_node_number(self.number_constant(-1.0)));
        }
    }

    pub unsafe fn generate_holey_doubles(
        &self,
        variant: SearchVariant,
        elements: TNode<FixedDoubleArray>,
        search_element: TNode<Object>,
        array_length: TNode<Smi>,
        from_index: TNode<Smi>,
    ) {
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            index_var = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(self.smi_untag(from_index), self.base_code_assembler.p())
        );
        let array_length_untagged = self.positive_smi_untag(array_length);
        rt::object!(
            nan_loop = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                index_var.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            not_nan_case =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            not_nan_loop = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                index_var.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            hole_loop = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                index_var.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            search_notnan =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            return_found =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            return_not_found =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            TypedCodeAssemblerVariable<Float64T>,
            search_num = TypedCodeAssemblerVariable::<Float64T>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_FLOAT64_T as u8 },
            >(self.base_code_assembler.p())
        );
        search_num.assign(self.float64_constant(0.0));
        self.goto_if_not(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(search_element))),
            search_notnan,
            GotoHint::None,
        );
        search_num.assign(self.smi_to_float64(cast!(self, search_element, Object, Smi)));
        self.goto(not_nan_case);
        self.bind(search_notnan);
        self.goto_if(
            TNode::from_t_node(self.is_undefined(
                search_element,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_166_VALUE.p() }),
            )),
            hole_loop,
            GotoHint::None,
        );
        self.goto_if_not(
            TNode::from_t_node(self.base_torque_generated_exported_macros_assembler.IsHeapNumber(cast!(
                self,
                search_element,
                Object,
                HeapObject
            ))),
            return_not_found,
            GotoHint::None,
        );
        search_num.assign(self.load_heap_number_value(cast!(self, search_element, Object, HeapObject)));
        let nan_handling: Ptr<CodeAssemblerLabel> =
            if matches!(variant, SearchVariant::Includes) { nan_loop } else { return_not_found };
        self.branch_if_float64_is_nan(search_num.value(), nan_handling, not_nan_case);
        self.bind(not_nan_case);
        // Use unique_int32_constant instead of BoolConstant here in order to ensure
        // that the graph structure does not depend on the value of the predicate
        // (BoolConstant uses cached nodes).
        self.goto_if_not(
            TNode::from_t_node_int32_t(self.unique_int32_constant(self.can_vectorize as i32)),
            not_nan_loop,
            GotoHint::None,
        );
        {
            rt::object!(
                simd_call =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.branch_integral_t(
                TNode::from_t_node(self.uint_ptr_less_than(
                    TNode::from_t_node_int_ptr_t(array_length_untagged),
                    TNode::from_t_node_int_ptr_t(self.int_ptr_constant(self.simd_threshold as isize)),
                )),
                not_nan_loop,
                simd_call,
                BranchHint::None,
            );
            self.bind(simd_call);
            let simd_function = self.external_constant(ExternalReference::array_indexof_includes_double());
            let result = self.unchecked_cast::<IntPtrT>(
                self.call_c_function_with_4_cargs::<FixedDoubleArray, IntPtrT, IntPtrT, Object>(
                    simd_function.to_node_ptr(),
                    optional_3::from_value(MachineType::UintPtr()),
                    make_pair::<MachineType, Ptr<TNode<FixedDoubleArray>>, _, _, MachineType, TNode<FixedDoubleArray>>(
                        MachineType::TaggedPointer(),
                        elements,
                    ),
                    make_pair::<MachineType, Ptr<TNode<IntPtrT>>, _, _, MachineType, TNode<IntPtrT>>(
                        MachineType::UintPtr(),
                        array_length_untagged,
                    ),
                    make_pair::<MachineType, TNode<IntPtrT>, _, _, MachineType, TNode<IntPtrT>>(
                        MachineType::UintPtr(),
                        index_var.value(),
                    ),
                    make_pair::<MachineType, Ptr<TNode<Object>>, _, _, MachineType, TNode<Object>>(
                        MachineType::TaggedPointer(),
                        search_element,
                    ),
                ),
            );
            index_var.assign(self.reinterpret_cast::<IntPtrT>(result.to_node_ptr()));
            self.branch_integral_t(
                TNode::from_t_node(self.int_ptr_less_than(
                    TNode::from_t_node_int_ptr_t(index_var.value()),
                    TNode::from_t_node_int_ptr_t(self.int_ptr_constant(0)),
                )),
                return_not_found,
                return_found,
                BranchHint::None,
            );
        }
        self.bind(not_nan_loop);
        {
            rt::object!(
                continue_loop =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto_if_not(
                TNode::from_t_node(self.uint_ptr_less_than(
                    TNode::from_t_node_int_ptr_t(index_var.value()),
                    TNode::from_t_node_int_ptr_t(array_length_untagged),
                )),
                return_not_found,
                GotoHint::None,
            );
            // No need for hole checking here; the following Float64Equal will
            // return 'not equal' for holes anyway.
            let element_k = self.load_fixed_double_array_element(
                elements,
                index_var.value(),
                Ptr::null(),
                Ptr::null(),
                MachineType::Float64(),
            );
            self.branch_integral_t(
                TNode::from_t_node(self.float64_equal(element_k, search_num.value())),
                return_found,
                continue_loop,
                BranchHint::None,
            );
            self.bind(continue_loop);
            self.increment::<IntPtrT>(index_var, 1);
            self.goto(not_nan_loop);
        }
        // Array.p.includes uses same_value_zero comparisons, where NaN == NaN.
        if matches!(variant, SearchVariant::Includes) {
            self.bind(nan_loop);
            rt::object!(
                continue_loop =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto_if_not(
                TNode::from_t_node(self.uint_ptr_less_than(
                    TNode::from_t_node_int_ptr_t(index_var.value()),
                    TNode::from_t_node_int_ptr_t(array_length_untagged),
                )),
                return_not_found,
                GotoHint::None,
            );
            // Load double value or continue if it's the hole NaN.
            let element_k = self.load_fixed_double_array_element(
                elements,
                index_var.value(),
                continue_loop,
                continue_loop,
                MachineType::Float64(),
            );
            self.branch_if_float64_is_nan(element_k, return_found, continue_loop);
            self.bind(continue_loop);
            self.increment::<IntPtrT>(index_var, 1);
            self.goto(nan_loop);
        }
        // Array.p.includes treats the hole as undefined.
        self.bind(hole_loop);
        self.goto_if_not(
            TNode::from_t_node(self.uint_ptr_less_than(
                TNode::from_t_node_int_ptr_t(index_var.value()),
                TNode::from_t_node_int_ptr_t(array_length_untagged),
            )),
            return_not_found,
            GotoHint::None,
        );
        // Try to find undefined. If we find an explicit double encoded undefined,
        // go to `return_found`. For double holes, go to `return_found` only if we
        // check for existance of undefined. When computing the index, holes are
        // ignored (we don't pass a label).
        self.load_fixed_double_array_element(
            elements,
            index_var.value(),
            return_found,
            if matches!(variant, SearchVariant::Includes) { return_found } else { Ptr::null() },
            MachineType::None_(),
        );
        self.increment::<IntPtrT>(index_var, 1);
        self.goto(hole_loop);
        self.bind(return_found);
        if matches!(variant, SearchVariant::Includes) {
            self.return_(TNode::from_t_node_true_read_only(self.true_constant()));
        } else {
            self.return_(TNode::from_t_node_smi(self.smi_tag(index_var.value())));
        }
        self.bind(return_not_found);
        if matches!(variant, SearchVariant::Includes) {
            self.return_(TNode::from_t_node_false_read_only(self.false_constant()));
        } else {
            self.return_(TNode::from_t_node_number(self.number_constant(-1.0)));
        }
    }
}

/// https://tc39.es/ecma262/#sec-array.prototype.includes
#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayIncludesAssembler {
    pub base: ArrayIncludesIndexofAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(ArrayIncludesAssembler, base: ArrayIncludesIndexofAssembler);

#[cfg(feature = "builtins")]
impl ArrayIncludesAssembler {
    pub unsafe fn generate_array_includes_impl(&self) {
        let argc =
            self.change_int32_to_int_ptr(TNode::from_t_node_int32_t(self.unchecked_parameter(
                BuiltinArrayIncludesInterfaceDescriptorParameterIndices_64::JSActualArgumentsCount,
            )));
        let context = self.parameter(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_64::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1447_VALUE.p() }),
        );
        self.generate(SearchVariant::Includes, argc, context);
    }

    #[inline]
    pub unsafe fn destroy(&self) { ArrayIncludesIndexofAssembler::destroy(self); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArrayIncludes(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-array.prototype.includes
        rt::object!(assembler = ArrayIncludesAssembler::construct(state));
        state.set_initial_debug_information(
            c"ArrayIncludes".p(),
            c"../../src/builtins/builtins-array-gen.cc".p(),
            1430,
        );
        assembler.emit_builtin_prolog(builtin::ArrayIncludes);
        assembler.generate_array_includes_impl();
    }
}

#[cfg(feature = "builtins")]
impl ArrayIncludesAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        ArrayIncludesIndexofAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-array.prototype.includes
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArrayIncludesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayIncludesAssembler) { ArrayIncludesAssembler::destroy(&*this) }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayIncludesSmiAssembler {
    pub base: ArrayIncludesIndexofAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(ArrayIncludesSmiAssembler, base: ArrayIncludesIndexofAssembler);

#[cfg(feature = "builtins")]
impl ArrayIncludesSmiAssembler {
    pub unsafe fn generate_array_includes_smi_impl(&self) {
        let context = self.parameter::<Context>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_2::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_68_VALUE.p() }),
        );
        let elements = self.parameter::<FixedArray>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_2::Elements,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1680_VALUE.p() }),
        );
        let search_element = self.parameter::<Object>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_2::SearchElement,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1887_VALUE.p() }),
        );
        let array_length = self.parameter::<Smi>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_2::Length,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_520_VALUE.p() }),
        );
        let from_index = self.parameter::<Smi>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_2::FromIndex,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_238_VALUE.p() }),
        );
        self.generate_smi_or_object(
            SearchVariant::Includes,
            context,
            elements,
            search_element,
            array_length,
            from_index,
            SimpleElementKind::SmiOrHole,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { ArrayIncludesIndexofAssembler::destroy(self); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArrayIncludesSmi(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ArrayIncludesSmiAssembler::construct(state));
        state.set_initial_debug_information(
            c"ArrayIncludesSmi".p(),
            c"../../src/builtins/builtins-array-gen.cc".p(),
            1438,
        );
        assembler.emit_builtin_prolog(builtin::ArrayIncludesSmi);
        assembler.generate_array_includes_smi_impl();
    }
}

#[cfg(feature = "builtins")]
impl ArrayIncludesSmiAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        ArrayIncludesIndexofAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_2,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(self, index as i32, loc)
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArrayIncludesSmiAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayIncludesSmiAssembler) { ArrayIncludesSmiAssembler::destroy(&*this) }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayIncludesSmiOrObjectAssembler {
    pub base: ArrayIncludesIndexofAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(ArrayIncludesSmiOrObjectAssembler, base: ArrayIncludesIndexofAssembler);

#[cfg(feature = "builtins")]
impl ArrayIncludesSmiOrObjectAssembler {
    pub unsafe fn generate_array_includes_smi_or_object_impl(&self) {
        let context = self.parameter::<Context>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_3::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_198_VALUE.p() }),
        );
        let elements = self.parameter::<FixedArray>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_3::Elements,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1350_VALUE.p() }),
        );
        let search_element = self.parameter::<Object>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_3::SearchElement,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1988_VALUE.p() }),
        );
        let array_length = self.parameter::<Smi>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_3::Length,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1243_VALUE.p() }),
        );
        let from_index = self.parameter::<Smi>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_3::FromIndex,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_662_VALUE.p() }),
        );
        self.generate_smi_or_object(
            SearchVariant::Includes,
            context,
            elements,
            search_element,
            array_length,
            from_index,
            SimpleElementKind::Any,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { ArrayIncludesIndexofAssembler::destroy(self); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArrayIncludesSmiOrObject(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ArrayIncludesSmiOrObjectAssembler::construct(state));
        state.set_initial_debug_information(
            c"ArrayIncludesSmiOrObject".p(),
            c"../../src/builtins/builtins-array-gen.cc".p(),
            1449,
        );
        assembler.emit_builtin_prolog(builtin::ArrayIncludesSmiOrObject);
        assembler.generate_array_includes_smi_or_object_impl();
    }
}

#[cfg(feature = "builtins")]
impl ArrayIncludesSmiOrObjectAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        ArrayIncludesIndexofAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_3,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(self, index as i32, loc)
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArrayIncludesSmiOrObjectAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayIncludesSmiOrObjectAssembler) {
        ArrayIncludesSmiOrObjectAssembler::destroy(&*this)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayIncludesPackedDoublesAssembler {
    pub base: ArrayIncludesIndexofAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(ArrayIncludesPackedDoublesAssembler, base: ArrayIncludesIndexofAssembler);

#[cfg(feature = "builtins")]
impl ArrayIncludesPackedDoublesAssembler {
    pub unsafe fn generate_array_includes_packed_doubles_impl(&self) {
        let elements = self.parameter::<FixedArrayBase>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_12::Elements,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_802_VALUE.p() }),
        );
        let search_element = self.parameter::<Object>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_12::SearchElement,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1025_VALUE.p() }),
        );
        let array_length = self.parameter::<Smi>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_12::Length,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_734_VALUE.p() }),
        );
        let from_index = self.parameter::<Smi>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_12::FromIndex,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_822_VALUE.p() }),
        );
        self.return_if_empty(array_length, TNode::from_t_node_false_read_only(self.false_constant()));
        self.generate_packed_doubles(
            SearchVariant::Includes,
            cast!(self, elements, FixedArrayBase, FixedDoubleArray),
            search_element,
            array_length,
            from_index,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { ArrayIncludesIndexofAssembler::destroy(self); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArrayIncludesPackedDoubles(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ArrayIncludesPackedDoublesAssembler::construct(state));
        state.set_initial_debug_information(
            c"ArrayIncludesPackedDoubles".p(),
            c"../../src/builtins/builtins-array-gen.cc".p(),
            1460,
        );
        assembler.emit_builtin_prolog(builtin::ArrayIncludesPackedDoubles);
        assembler.generate_array_includes_packed_doubles_impl();
    }
}

#[cfg(feature = "builtins")]
impl ArrayIncludesPackedDoublesAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        ArrayIncludesIndexofAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_12,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(self, index as i32, loc)
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArrayIncludesPackedDoublesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayIncludesPackedDoublesAssembler) {
        ArrayIncludesPackedDoublesAssembler::destroy(&*this)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayIncludesHoleyDoublesAssembler {
    pub base: ArrayIncludesIndexofAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(ArrayIncludesHoleyDoublesAssembler, base: ArrayIncludesIndexofAssembler);

#[cfg(feature = "builtins")]
impl ArrayIncludesHoleyDoublesAssembler {
    pub unsafe fn generate_array_includes_holey_doubles_impl(&self) {
        let elements = self.parameter::<FixedArrayBase>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_11::Elements,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1149_VALUE.p() }),
        );
        let search_element = self.parameter::<Object>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_11::SearchElement,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1403_VALUE.p() }),
        );
        let array_length = self.parameter::<Smi>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_11::Length,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_989_VALUE.p() }),
        );
        let from_index = self.parameter::<Smi>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_11::FromIndex,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_426_VALUE.p() }),
        );
        self.return_if_empty(array_length, TNode::from_t_node_false_read_only(self.false_constant()));
        self.generate_holey_doubles(
            SearchVariant::Includes,
            cast!(self, elements, FixedArrayBase, FixedDoubleArray),
            search_element,
            array_length,
            from_index,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { ArrayIncludesIndexofAssembler::destroy(self); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArrayIncludesHoleyDoubles(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ArrayIncludesHoleyDoublesAssembler::construct(state));
        state.set_initial_debug_information(
            c"ArrayIncludesHoleyDoubles".p(),
            c"../../src/builtins/builtins-array-gen.cc".p(),
            1471,
        );
        assembler.emit_builtin_prolog(builtin::ArrayIncludesHoleyDoubles);
        assembler.generate_array_includes_holey_doubles_impl();
    }
}

#[cfg(feature = "builtins")]
impl ArrayIncludesHoleyDoublesAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        ArrayIncludesIndexofAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_11,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(self, index as i32, loc)
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArrayIncludesHoleyDoublesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayIncludesHoleyDoublesAssembler) {
        ArrayIncludesHoleyDoublesAssembler::destroy(&*this)
    }
}

/// https://tc39.es/ecma262/#sec-array.prototype.indexof
#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayIndexOfAssembler {
    pub base: ArrayIncludesIndexofAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(ArrayIndexOfAssembler, base: ArrayIncludesIndexofAssembler);

#[cfg(feature = "builtins")]
impl ArrayIndexOfAssembler {
    pub unsafe fn generate_array_index_of_impl(&self) {
        let argc =
            self.change_int32_to_int_ptr(TNode::from_t_node_int32_t(self.unchecked_parameter(
                BuiltinArrayIncludesInterfaceDescriptorParameterIndices_65::JSActualArgumentsCount,
            )));
        let context = self.parameter(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_65::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1163_VALUE.p() }),
        );
        self.generate(SearchVariant::IndexOf, argc, context);
    }

    #[inline]
    pub unsafe fn destroy(&self) { ArrayIncludesIndexofAssembler::destroy(self); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArrayIndexOf(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-array.prototype.indexof
        rt::object!(assembler = ArrayIndexOfAssembler::construct(state));
        state.set_initial_debug_information(c"ArrayIndexOf".p(), c"../../src/builtins/builtins-array-gen.cc".p(), 1483);
        assembler.emit_builtin_prolog(builtin::ArrayIndexOf);
        assembler.generate_array_index_of_impl();
    }
}

#[cfg(feature = "builtins")]
impl ArrayIndexOfAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        ArrayIncludesIndexofAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-array.prototype.indexof
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArrayIndexOfAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayIndexOfAssembler) { ArrayIndexOfAssembler::destroy(&*this) }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayIndexOfSmiAssembler {
    pub base: ArrayIncludesIndexofAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(ArrayIndexOfSmiAssembler, base: ArrayIncludesIndexofAssembler);

#[cfg(feature = "builtins")]
impl ArrayIndexOfSmiAssembler {
    pub unsafe fn generate_array_index_of_smi_impl(&self) {
        let context = self.parameter::<Context>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_4::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1024_VALUE.p() }),
        );
        let elements = self.parameter::<FixedArray>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_4::Elements,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_107_VALUE.p() }),
        );
        let search_element = self.parameter::<Object>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_4::SearchElement,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_773_VALUE.p() }),
        );
        let array_length = self.parameter::<Smi>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_4::Length,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2100_VALUE.p() }),
        );
        let from_index = self.parameter::<Smi>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_4::FromIndex,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1711_VALUE.p() }),
        );
        self.generate_smi_or_object(
            SearchVariant::IndexOf,
            context,
            elements,
            search_element,
            array_length,
            from_index,
            SimpleElementKind::SmiOrHole,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { ArrayIncludesIndexofAssembler::destroy(self); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArrayIndexOfSmi(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ArrayIndexOfSmiAssembler::construct(state));
        state.set_initial_debug_information(
            c"ArrayIndexOfSmi".p(),
            c"../../src/builtins/builtins-array-gen.cc".p(),
            1491,
        );
        assembler.emit_builtin_prolog(builtin::ArrayIndexOfSmi);
        assembler.generate_array_index_of_smi_impl();
    }
}

#[cfg(feature = "builtins")]
impl ArrayIndexOfSmiAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        ArrayIncludesIndexofAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_4,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(self, index as i32, loc)
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArrayIndexOfSmiAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayIndexOfSmiAssembler) { ArrayIndexOfSmiAssembler::destroy(&*this) }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayIndexOfSmiOrObjectAssembler {
    pub base: ArrayIncludesIndexofAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(ArrayIndexOfSmiOrObjectAssembler, base: ArrayIncludesIndexofAssembler);

#[cfg(feature = "builtins")]
impl ArrayIndexOfSmiOrObjectAssembler {
    pub unsafe fn generate_array_index_of_smi_or_object_impl(&self) {
        let context = self.parameter::<Context>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_5::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_478_VALUE.p() }),
        );
        let elements = self.parameter::<FixedArray>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_5::Elements,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_620_VALUE.p() }),
        );
        let search_element = self.parameter::<Object>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_5::SearchElement,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1449_VALUE.p() }),
        );
        let array_length = self.parameter::<Smi>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_5::Length,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1028_VALUE.p() }),
        );
        let from_index = self.parameter::<Smi>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_5::FromIndex,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_87_VALUE.p() }),
        );
        self.generate_smi_or_object(
            SearchVariant::IndexOf,
            context,
            elements,
            search_element,
            array_length,
            from_index,
            SimpleElementKind::Any,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { ArrayIncludesIndexofAssembler::destroy(self); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArrayIndexOfSmiOrObject(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ArrayIndexOfSmiOrObjectAssembler::construct(state));
        state.set_initial_debug_information(
            c"ArrayIndexOfSmiOrObject".p(),
            c"../../src/builtins/builtins-array-gen.cc".p(),
            1502,
        );
        assembler.emit_builtin_prolog(builtin::ArrayIndexOfSmiOrObject);
        assembler.generate_array_index_of_smi_or_object_impl();
    }
}

#[cfg(feature = "builtins")]
impl ArrayIndexOfSmiOrObjectAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        ArrayIncludesIndexofAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_5,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(self, index as i32, loc)
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArrayIndexOfSmiOrObjectAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayIndexOfSmiOrObjectAssembler) { ArrayIndexOfSmiOrObjectAssembler::destroy(&*this) }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayIndexOfPackedDoublesAssembler {
    pub base: ArrayIncludesIndexofAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(ArrayIndexOfPackedDoublesAssembler, base: ArrayIncludesIndexofAssembler);

#[cfg(feature = "builtins")]
impl ArrayIndexOfPackedDoublesAssembler {
    pub unsafe fn generate_array_index_of_packed_doubles_impl(&self) {
        let elements = self.parameter::<FixedArrayBase>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_14::Elements,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1155_VALUE.p() }),
        );
        let search_element = self.parameter::<Object>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_14::SearchElement,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1395_VALUE.p() }),
        );
        let array_length = self.parameter::<Smi>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_14::Length,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1720_VALUE.p() }),
        );
        let from_index = self.parameter::<Smi>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_14::FromIndex,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2004_VALUE.p() }),
        );
        self.return_if_empty(array_length, TNode::from_t_node_number(self.number_constant(-1.0)));
        self.generate_packed_doubles(
            SearchVariant::IndexOf,
            cast!(self, elements, FixedArrayBase, FixedDoubleArray),
            search_element,
            array_length,
            from_index,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { ArrayIncludesIndexofAssembler::destroy(self); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArrayIndexOfPackedDoubles(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ArrayIndexOfPackedDoublesAssembler::construct(state));
        state.set_initial_debug_information(
            c"ArrayIndexOfPackedDoubles".p(),
            c"../../src/builtins/builtins-array-gen.cc".p(),
            1513,
        );
        assembler.emit_builtin_prolog(builtin::ArrayIndexOfPackedDoubles);
        assembler.generate_array_index_of_packed_doubles_impl();
    }
}

#[cfg(feature = "builtins")]
impl ArrayIndexOfPackedDoublesAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        ArrayIncludesIndexofAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_14,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(self, index as i32, loc)
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArrayIndexOfPackedDoublesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayIndexOfPackedDoublesAssembler) {
        ArrayIndexOfPackedDoublesAssembler::destroy(&*this)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayIndexOfHoleyDoublesAssembler {
    pub base: ArrayIncludesIndexofAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(ArrayIndexOfHoleyDoublesAssembler, base: ArrayIncludesIndexofAssembler);

#[cfg(feature = "builtins")]
impl ArrayIndexOfHoleyDoublesAssembler {
    pub unsafe fn generate_array_index_of_holey_doubles_impl(&self) {
        let elements = self.parameter::<FixedArrayBase>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_13::Elements,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_294_VALUE.p() }),
        );
        let search_element = self.parameter::<Object>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_13::SearchElement,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_48_VALUE.p() }),
        );
        let array_length = self.parameter::<Smi>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_13::Length,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1657_VALUE.p() }),
        );
        let from_index = self.parameter::<Smi>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_13::FromIndex,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_305_VALUE.p() }),
        );
        self.return_if_empty(array_length, TNode::from_t_node_number(self.number_constant(-1.0)));
        self.generate_holey_doubles(
            SearchVariant::IndexOf,
            cast!(self, elements, FixedArrayBase, FixedDoubleArray),
            search_element,
            array_length,
            from_index,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { ArrayIncludesIndexofAssembler::destroy(self); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArrayIndexOfHoleyDoubles(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ArrayIndexOfHoleyDoublesAssembler::construct(state));
        state.set_initial_debug_information(
            c"ArrayIndexOfHoleyDoubles".p(),
            c"../../src/builtins/builtins-array-gen.cc".p(),
            1524,
        );
        assembler.emit_builtin_prolog(builtin::ArrayIndexOfHoleyDoubles);
        assembler.generate_array_index_of_holey_doubles_impl();
    }
}

#[cfg(feature = "builtins")]
impl ArrayIndexOfHoleyDoublesAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        ArrayIncludesIndexofAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_13,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(self, index as i32, loc)
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArrayIndexOfHoleyDoublesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayIndexOfHoleyDoublesAssembler) {
        ArrayIndexOfHoleyDoublesAssembler::destroy(&*this)
    }
}

/// https://tc39.es/ecma262/#sec-array.prototype.values
#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayPrototypeValuesAssembler {
    pub base: CodeStubAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(ArrayPrototypeValuesAssembler, base: CodeStubAssembler);

#[cfg(feature = "builtins")]
impl ArrayPrototypeValuesAssembler {
    pub unsafe fn generate_array_prototype_values_impl(&self) {
        let context = self.parameter::<NativeContext>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_71::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_843_VALUE.p() }),
        );
        let receiver = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_71::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1132_VALUE.p() }),
        );
        self.return_(TNode::from_t_node_js_array_iterator(
            self.base_torque_generated_exported_macros_assembler.CreateArrayIterator_2(
                context,
                self.to_object_inline(TNode::from_t_node_native_context(context), receiver),
                IterationKind::Values,
            ),
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArrayPrototypeValues(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-array.prototype.values
        rt::object!(assembler = ArrayPrototypeValuesAssembler::construct(state));
        state.set_initial_debug_information(
            c"ArrayPrototypeValues".p(),
            c"../../src/builtins/builtins-array-gen.cc".p(),
            1536,
        );
        assembler.emit_builtin_prolog(builtin::ArrayPrototypeValues);
        assembler.generate_array_prototype_values_impl();
    }
}

#[cfg(feature = "builtins")]
impl ArrayPrototypeValuesAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CodeStubAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-array.prototype.values
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_71,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-array.prototype.values
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArrayPrototypeValuesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayPrototypeValuesAssembler) { ArrayPrototypeValuesAssembler::destroy(&*this) }
}

/// https://tc39.es/ecma262/#sec-array.prototype.entries
#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayPrototypeEntriesAssembler {
    pub base: CodeStubAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(ArrayPrototypeEntriesAssembler, base: CodeStubAssembler);

#[cfg(feature = "builtins")]
impl ArrayPrototypeEntriesAssembler {
    pub unsafe fn generate_array_prototype_entries_impl(&self) {
        let context = self.parameter::<NativeContext>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_67::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1666_VALUE.p() }),
        );
        let receiver = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_67::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_265_VALUE.p() }),
        );
        self.return_(TNode::from_t_node_js_array_iterator(
            self.base_torque_generated_exported_macros_assembler.CreateArrayIterator_2(
                context,
                self.to_object_inline(TNode::from_t_node_native_context(context), receiver),
                IterationKind::Entries,
            ),
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArrayPrototypeEntries(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-array.prototype.entries
        rt::object!(assembler = ArrayPrototypeEntriesAssembler::construct(state));
        state.set_initial_debug_information(
            c"ArrayPrototypeEntries".p(),
            c"../../src/builtins/builtins-array-gen.cc".p(),
            1544,
        );
        assembler.emit_builtin_prolog(builtin::ArrayPrototypeEntries);
        assembler.generate_array_prototype_entries_impl();
    }
}

#[cfg(feature = "builtins")]
impl ArrayPrototypeEntriesAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CodeStubAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-array.prototype.entries
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_67,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-array.prototype.entries
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArrayPrototypeEntriesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayPrototypeEntriesAssembler) { ArrayPrototypeEntriesAssembler::destroy(&*this) }
}

/// https://tc39.es/ecma262/#sec-array.prototype.keys
#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayPrototypeKeysAssembler {
    pub base: CodeStubAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(ArrayPrototypeKeysAssembler, base: CodeStubAssembler);

#[cfg(feature = "builtins")]
impl ArrayPrototypeKeysAssembler {
    pub unsafe fn generate_array_prototype_keys_impl(&self) {
        let context = self.parameter::<NativeContext>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_68::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1686_VALUE.p() }),
        );
        let receiver = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_68::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_144_VALUE.p() }),
        );
        self.return_(TNode::from_t_node_js_array_iterator(
            self.base_torque_generated_exported_macros_assembler.CreateArrayIterator_2(
                context,
                self.to_object_inline(TNode::from_t_node_native_context(context), receiver),
                IterationKind::Keys,
            ),
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArrayPrototypeKeys(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-array.prototype.keys
        rt::object!(assembler = ArrayPrototypeKeysAssembler::construct(state));
        state.set_initial_debug_information(
            c"ArrayPrototypeKeys".p(),
            c"../../src/builtins/builtins-array-gen.cc".p(),
            1552,
        );
        assembler.emit_builtin_prolog(builtin::ArrayPrototypeKeys);
        assembler.generate_array_prototype_keys_impl();
    }
}

#[cfg(feature = "builtins")]
impl ArrayPrototypeKeysAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CodeStubAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-array.prototype.keys
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_68,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-array.prototype.keys
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArrayPrototypeKeysAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayPrototypeKeysAssembler) { ArrayPrototypeKeysAssembler::destroy(&*this) }
}

/// https://tc39.es/ecma262/#sec-%arrayiteratorprototype%.next
#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayIteratorPrototypeNextAssembler {
    pub base: CodeStubAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(ArrayIteratorPrototypeNextAssembler, base: CodeStubAssembler);

#[cfg(feature = "builtins")]
impl ArrayIteratorPrototypeNextAssembler {
    pub unsafe fn generate_array_iterator_prototype_next_impl(&self) {
        let method_name = c"Array Iterator.prototype.next".p();
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_66::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1217_VALUE.p() }),
        );
        let maybe_iterator = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_66::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1093_VALUE.p() }),
        );
        rt::object!(
            TypedCodeAssemblerVariable<Boolean>,
            var_done = TypedCodeAssemblerVariable::<Boolean>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_BOOLEAN as u8 },
            >(
                TNode::<Boolean>::from_t_node_true_read_only(self.true_constant()),
                self.base_code_assembler.p()
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_value = TypedCodeAssemblerVariable::<Object>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(
                TNode::<Object>::from_t_node_undefined_read_only(self.undefined_constant()),
                self.base_code_assembler.p()
            )
        );
        rt::object!(
            allocate_entry_if_needed =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            allocate_iterator_result =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_typedarray =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_other = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            if_array = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_generic = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            set_done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        // If O does not have all of the internal slots of an Array Iterator Instance
        // (22.1.5.3), throw a type_error exception
        self.throw_if_not_instance_type(context, maybe_iterator, instance_types::JS_ARRAY_ITERATOR_TYPE, method_name);
        let iterator = cast!(self, maybe_iterator, Object, JSArrayIterator);
        // Let a be O.[[IteratedObject]].
        let array = self.base_torque_generated_exported_macros_assembler.LoadJSArrayIteratorIteratedObject(iterator);
        // Let index be O.[[ArrayIteratorNextIndex]].
        let index = self.base_torque_generated_exported_macros_assembler.LoadJSArrayIteratorNextIndex(iterator);
        rt::object!(
            TypedCodeAssemblerVariable<Number>,
            var_max_length = TypedCodeAssemblerVariable::<Number>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_NUMBER as u8 },
            >(self.number_constant(MAX_SAFE_INTEGER), self.base_code_assembler.p())
        );
        // Dispatch based on the type of the {array}.
        let array_map = self.load_map(TNode::from_t_node_js_receiver(array));
        let array_type = self.load_map_instance_type(array_map);
        self.goto_if(
            TNode::from_t_node(
                self.instance_type_equal(TNode::from_t_node_uint16_t(array_type), instance_types::JS_ARRAY_TYPE as i32),
            ),
            if_array,
            GotoHint::None,
        );
        self.goto_if_number_greater_than_or_equal(index, var_max_length.value(), allocate_iterator_result);
        // For performance we don't check against the detached instance type here, as
        // this is a very uncommon case. Instead it will be handled in if_oob.
        self.branch_integral_t(
            TNode::from_t_node(
                self.is_js_typed_array_instance_type_maybe_false_if_detached(TNode::from_t_node_uint16_t(array_type)),
            ),
            if_typedarray,
            if_other,
            BranchHint::None,
        );
        rt::object!(
            if_detached_typed_array =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.bind(if_array);
        {
            // If {array} is a JSArray, then the {index} must be in Unsigned32 range.
            var_max_length.assign(self.number_constant(MAX_UINT32 as f64));
            // Check that the {index} is within range for the {array}. We handle all
            // kinds of JSArray's here, so we do the computation on Uint32.
            let index32 = self.change_non_negative_number_to_uint32(index);
            self.goto_if(
                TNode::from_t_node(self.uint32_greater_than_or_equal(
                    TNode::from_t_node_uint32_t(index32),
                    TNode::from_t_node_uint32_t(self.uint32_constant(MAX_UINT32)),
                )),
                allocate_iterator_result,
                GotoHint::None,
            );
            let length32 = self.change_non_negative_number_to_uint32(
                self.base_torque_generated_exported_macros_assembler
                    .LoadJSArrayLength(cast!(self, array, JSReceiver, JSArray)),
            );
            self.goto_if_not(
                TNode::from_t_node(
                    self.uint32_less_than(TNode::from_t_node_uint32_t(index32), TNode::from_t_node_uint32_t(length32)),
                ),
                set_done,
                GotoHint::None,
            );
            self.base_torque_generated_exported_macros_assembler.StoreJSArrayIteratorNextIndex(
                iterator,
                self.change_uint32_to_tagged(self.uint32_add(index32, self.uint32_constant(1))),
            );
            var_done.assign(TNode::<Boolean>::from_t_node_false_read_only(self.false_constant()));
            var_value.assign(TNode::<Object>::from_t_node_number(index));
            self.goto_if(
                TNode::from_t_node(self.word32_equal_word32_t(
                    TNode::from_t_node_int32_t(self.load_and_untag_to_word32_object_field(
                        TNode::from_t_node_js_array_iterator(iterator),
                        offset_of!(JSArrayIterator, kind) as i32,
                    )),
                    TNode::from_t_node_int32_t(self.int32_constant(IterationKind::Keys as i32)),
                )),
                allocate_iterator_result,
                GotoHint::None,
            );
            rt::object!(
                if_hole = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            let elements_kind = self.load_map_elements_kind(array_map);
            let elements = self.load_elements(cast!(self, array, JSReceiver, JSObject));
            self.goto_if_force_slow_path(if_generic);
            var_value.assign(self.load_fixed_array_base_element_as_tagged(
                elements,
                self.signed_word_t(TNode::from_t_node_uint_ptr_t(
                    self.change_uint32_to_word(TNode::from_t_node_uint32_t(index32)),
                )),
                elements_kind,
                if_generic,
                if_hole,
            ));
            self.goto(allocate_entry_if_needed);
            self.bind(if_hole);
            self.goto_if(TNode::from_t_node(self.is_no_elements_protector_cell_invalid()), if_generic, GotoHint::None);
            self.goto_if_not(
                TNode::from_t_node(self.is_prototype_initial_array_prototype(context, array_map)),
                if_generic,
                GotoHint::None,
            );
            var_value.assign(TNode::<Object>::from_t_node_undefined_read_only(self.undefined_constant()));
            self.goto(allocate_entry_if_needed);
        }
        self.bind(if_other);
        self.goto_if(
            TNode::from_t_node(self.instance_type_equal(
                TNode::from_t_node_uint16_t(array_type),
                instance_types::JS_DETACHED_TYPED_ARRAY_TYPE as i32,
            )),
            if_detached_typed_array,
            GotoHint::None,
        );
        // We cannot enter here with either JSArray's or JSTypedArray's.
        // Check that the {index} is within the bounds of the {array}s "length".
        let length = cast!(
            self,
            self.call_builtin_with_arg::<Object, JSAny>(
                builtin::ToLength,
                TNode::from_t_node_context(context),
                self.get_property(
                    context,
                    TNode::from_t_node_js_receiver(array),
                    Handle_2::from_handle(self.factory().length_string())
                )
            ),
            Object,
            Number
        );
        self.goto_if_number_greater_than_or_equal(index, length, set_done);
        // Detached typed array must have length 0.
        self.base_torque_generated_exported_macros_assembler
            .StoreJSArrayIteratorNextIndex(iterator, self.number_inc(index));
        var_done.assign(TNode::<Boolean>::from_t_node_false_read_only(self.false_constant()));
        var_value.assign(TNode::<Object>::from_t_node_number(index));
        self.branch_integral_t(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_int32_t(self.load_and_untag_to_word32_object_field(
                    TNode::from_t_node_js_array_iterator(iterator),
                    offset_of!(JSArrayIterator, kind) as i32,
                )),
                TNode::from_t_node_int32_t(self.int32_constant(IterationKind::Keys as i32)),
            )),
            allocate_iterator_result,
            if_generic,
            BranchHint::None,
        );
        self.bind(set_done);
        // Change the [[ArrayIteratorNextIndex]] such that the {iterator} will
        // never produce values anymore, because it will always fail the bounds
        // check. Note that this is different from what the specification does,
        // which is changing the [[IteratedObject]] to undefined, because leaving
        // [[IteratedObject]] alone helps TurboFan to generate better code with
        // the inlining in JSCallReducer::reduce_array_iterator_prototype_next().
        //
        // The terminal value we chose here depends on the type of the {array},
        // for JSArray's we use kMaxUInt32 so that TurboFan can always use
        // Word32 representation for fast-path indices (and this is safe since
        // the "length" of JSArray's is limited to Unsigned32 range).
        // And TypedArray does have JSArrayBuffer::kMaxSafeInteger also. For other
        // JSReceiver's we have to use kMaxSafeInteger, since the "length" can
        // be any arbitrary value in the safe integer range.
        self.base_torque_generated_exported_macros_assembler
            .StoreJSArrayIteratorNextIndex(iterator, var_max_length.value());
        self.goto(allocate_iterator_result);
        self.bind(if_generic);
        var_value.assign(TNode::<Object>::from_t_node_js_any(self.get_property_object(
            context,
            TNode::from_t_node_js_receiver(array),
            TNode::from_t_node_number(index),
        )));
        self.goto(allocate_entry_if_needed);
        self.bind(if_typedarray);
        // Overflowing uintptr range also means end of iteration.
        let index_uintptr = self
            .base_torque_generated_exported_macros_assembler
            .ChangeSafeIntegerNumberToUintPtr(index, allocate_iterator_result);
        // If we go outside of the {length}, we don't need to update the
        // [[ArrayIteratorNextIndex]] anymore, since a JSTypedArray's
        // length cannot change anymore, so this {iterator} will never
        // produce values again anyways.
        let length = self.load_js_typed_array_length_and_validate(
            cast!(self, array, JSReceiver, JSTypedArray),
            TypedArrayAccessMode::Read,
            if_detached_typed_array,
            optional_3::from_nullopt_t(NULLOPT),
        );
        self.goto_if_not(
            TNode::from_t_node(self.uint_ptr_less_than(
                TNode::from_t_node_uint_ptr_t(index_uintptr),
                TNode::from_t_node_uint_ptr_t(length),
            )),
            set_done,
            GotoHint::None,
        );
        // TODO(v8:4153): Consider storing next index as uintptr. Update this and
        // the relevant TurboFan code.
        self.base_torque_generated_exported_macros_assembler.StoreJSArrayIteratorNextIndex(
            iterator,
            self.change_uint_ptr_to_tagged(self.uint_ptr_add(index_uintptr, self.uint_ptr_constant(1))),
        );
        var_done.assign(TNode::<Boolean>::from_t_node_false_read_only(self.false_constant()));
        var_value.assign(TNode::<Object>::from_t_node_number(index));
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_int32_t(self.load_and_untag_to_word32_object_field(
                    TNode::from_t_node_js_array_iterator(iterator),
                    offset_of!(JSArrayIterator, kind) as i32,
                )),
                TNode::from_t_node_int32_t(self.int32_constant(IterationKind::Keys as i32)),
            )),
            allocate_iterator_result,
            GotoHint::None,
        );
        let elements_kind = self.load_map_elements_kind(array_map);
        let data_ptr = self.load_js_typed_array_data_ptr(cast!(self, array, JSReceiver, JSTypedArray));
        var_value.assign(TNode::<Object>::from_t_node_numeric(self.load_fixed_typed_array_element_as_tagged_int32_t(
            data_ptr,
            index_uintptr,
            elements_kind,
        )));
        self.goto(allocate_entry_if_needed);
        self.bind(if_detached_typed_array);
        self.throw_type_error(context, MessageTemplate::TypedArrayValidateErrorOperation, method_name, Ptr::null());
        self.bind(allocate_entry_if_needed);
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_int32_t(self.load_and_untag_to_word32_object_field(
                    TNode::from_t_node_js_array_iterator(iterator),
                    offset_of!(JSArrayIterator, kind) as i32,
                )),
                TNode::from_t_node_int32_t(self.int32_constant(IterationKind::Values as i32)),
            )),
            allocate_iterator_result,
            GotoHint::None,
        );
        let result =
            self.allocate_js_iterator_result_for_entry(context, TNode::from_t_node_number(index), var_value.value());
        self.return_(TNode::from_t_node_js_object(result));
        self.bind(allocate_iterator_result);
        let result = self.allocate_js_iterator_result(context, var_value.value(), var_done.value());
        self.return_(TNode::from_t_node_js_object(result));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArrayIteratorPrototypeNext(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-%arrayiteratorprototype%.next
        rt::object!(assembler = ArrayIteratorPrototypeNextAssembler::construct(state));
        state.set_initial_debug_information(
            c"ArrayIteratorPrototypeNext".p(),
            c"../../src/builtins/builtins-array-gen.cc".p(),
            1560,
        );
        assembler.emit_builtin_prolog(builtin::ArrayIteratorPrototypeNext);
        assembler.generate_array_iterator_prototype_next_impl();
    }
}

#[cfg(feature = "builtins")]
impl ArrayIteratorPrototypeNextAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CodeStubAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-%arrayiteratorprototype%.next
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_66,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-%arrayiteratorprototype%.next
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArrayIteratorPrototypeNextAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayIteratorPrototypeNextAssembler) {
        ArrayIteratorPrototypeNextAssembler::destroy(&*this)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayConstructorAssembler {
    pub base: ArrayBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(ArrayConstructorAssembler, base: ArrayBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl ArrayConstructorAssembler {
    pub unsafe fn generate_array_constructor_impl(&self) {
        // This is a trampoline to ArrayConstructorImpl which just adds
        // allocation_site parameter value and sets new_target if necessary.
        let context = self.parameter::<Context>(
            JSTrampolineDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_231_VALUE.p() }),
        );
        let function = self.parameter::<JSFunction>(
            JSTrampolineDescriptorParameterIndices::Target,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_402_VALUE.p() }),
        );
        let mut new_target = self.parameter::<Object>(
            JSTrampolineDescriptorParameterIndices::NewTarget,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1069_VALUE.p() }),
        );
        let argc = self.unchecked_parameter(JSTrampolineDescriptorParameterIndices::ActualArgumentsCount);
        // If new_target is undefined, then this is the 'Call' case, so set new_target
        // to function.
        new_target = self.select_constant::<Object, { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
            self.is_undefined(
                new_target,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1704_VALUE.p() }),
            ),
            TNode::<Object>::from_t_node_js_function(function),
            new_target,
        );
        // Run the native code for the Array function called as a normal function.
        let no_gc_site = TNode::<Oddball>::from_t_node_undefined_read_only(self.undefined_constant());
        self.tail_call_builtin_with_4_args::<JSFunction, Object, Int32T, Oddball>(
            builtin::ArrayConstructorImpl,
            TNode::from_t_node_context(context),
            function,
            new_target,
            argc,
            no_gc_site,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { ArrayBuiltinsAssembler::destroy(self); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArrayConstructor(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ArrayConstructorAssembler::construct(state));
        state.set_initial_debug_information(
            c"ArrayConstructor".p(),
            c"../../src/builtins/builtins-array-gen.cc".p(),
            1761,
        );
        assembler.emit_builtin_prolog(builtin::ArrayConstructor);
        assembler.generate_array_constructor_impl();
    }
}

#[cfg(feature = "builtins")]
impl ArrayConstructorAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { ArrayBuiltinsAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: JSTrampolineDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArrayConstructorAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayConstructorAssembler) { ArrayConstructorAssembler::destroy(&*this) }
}

#[cfg(feature = "builtins")]
impl ArrayBuiltinsAssembler {
    pub unsafe fn tail_call_array_constructor_stub(
        &self,
        callable: Ptr<Callable>,
        context: TNode<Context>,
        target: TNode<JSFunction>,
        allocation_site_or_undefined: TNode<HeapObject>,
        argc: TNode<Int32T>,
    ) {
        let code = self.heap_constant_no_hole::<Code, Handle_2<Code>>(callable.code());
        // We are going to call here ArrayNoArgumentsConstructor or
        // ArraySingleArgumentsConstructor which in addition to the register arguments
        // also expect some number of arguments on the expression stack.
        // Since
        // 1) incoming JS arguments are still on the stack,
        // 2) the ArrayNoArgumentsConstructor, ArraySingleArgumentsConstructor and
        //    ArrayNArgumentsConstructor are defined so that the register arguments
        //    are passed on the same registers,
        // in order to be able to generate a tail call to those builtins we do the
        // following trick here: we tail call to the constructor builtin using
        // ArrayNArgumentsConstructorDescriptor, so the tail call instruction
        // pops the current frame but leaves all the incoming JS arguments on the
        // expression stack so that the target builtin can still find them where it
        // expects.
        self.tail_call_stub_with_3_args::<JSFunction, HeapObject, Int32T>(
            Ptr::to(&mut ArrayNArgumentsConstructorDescriptor::new().base.base),
            code,
            TNode::from_t_node_context(context),
            target,
            allocation_site_or_undefined,
            argc,
        );
    }

    pub unsafe fn create_array_dispatch_no_argument(
        &self,
        context: TNode<Context>,
        target: TNode<JSFunction>,
        argc: TNode<Int32T>,
        mode: AllocationSiteOverrideMode,
        allocation_site: optional_3<TNode<AllocationSite>>,
    ) {
        if matches!(mode, AllocationSiteOverrideMode::DISABLE_ALLOCATION_SITES) {
            let callable =
                CodeFactory::array_no_argument_constructor(self.isolate(), get_initial_fast_elements_kind(), mode);
            self.tail_call_array_constructor_stub(
                callable.p(),
                context,
                target,
                TNode::from_t_node_undefined_read_only(self.undefined_constant()),
                argc,
            );
        } else {
            rt::dcheck!(matches!(mode, AllocationSiteOverrideMode::DONT_OVERRIDE));
            // DCHECK(allocation_site);
            let elements_kind = self.load_elements_kind_allocation_site(*allocation_site.deref_mut_2());
            // TODO(ishell): Compute the builtin index dynamically instead of
            // iterating over all expected elements kinds.
            let last_index = get_sequence_index_from_fast_elements_kind(ElementsKind::TERMINAL_FAST_ELEMENTS_KIND);
            let mut i: i32 = 0;
            while i <= last_index {
                {
                    rt::object!(
                        next = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred)
                    );
                    let kind = get_fast_elements_kind_from_sequence_index(i);
                    self.goto_if_not(
                        TNode::from_t_node(self.word32_equal_word32_t(
                            TNode::from_t_node_int32_t(elements_kind),
                            TNode::from_t_node_int32_t(self.int32_constant(kind as i32)),
                        )),
                        next,
                        GotoHint::None,
                    );
                    let callable = CodeFactory::array_no_argument_constructor(self.isolate(), kind, mode);
                    self.tail_call_array_constructor_stub(
                        callable.p(),
                        context,
                        target,
                        TNode::from_t_node_allocation_site(*allocation_site.deref_mut_2()),
                        argc,
                    );
                    self.bind(next);
                }
                i = i.wrapping_add(1);
            }
            // If we reached this point there is a problem.
            self.abort(AbortReason::UnexpectedElementsKindInArrayConstructor);
        }
    }

    pub unsafe fn create_array_dispatch_single_argument(
        &self,
        context: TNode<Context>,
        target: TNode<JSFunction>,
        argc: TNode<Int32T>,
        mode: AllocationSiteOverrideMode,
        allocation_site: optional_3<TNode<AllocationSite>>,
    ) {
        if matches!(mode, AllocationSiteOverrideMode::DISABLE_ALLOCATION_SITES) {
            let initial = get_initial_fast_elements_kind();
            let holey_initial = get_holey_elements_kind(initial);
            let callable = CodeFactory::array_single_argument_constructor(self.isolate(), holey_initial, mode);
            self.tail_call_array_constructor_stub(
                callable.p(),
                context,
                target,
                TNode::from_t_node_undefined_read_only(self.undefined_constant()),
                argc,
            );
        } else {
            rt::dcheck!(matches!(mode, AllocationSiteOverrideMode::DONT_OVERRIDE));
            // DCHECK(allocation_site);
            let transition_info = self.load_transition_info(*allocation_site.deref_mut_2());
            // Least significant bit in fast array elements kind means holeyness.
            const { assert!(ElementsKind::PACKED_SMI_ELEMENTS as i32 == 0) };
            const { assert!(ElementsKind::HOLEY_SMI_ELEMENTS as i32 == 1) };
            const { assert!(ElementsKind::PACKED_ELEMENTS as i32 == 2) };
            const { assert!(ElementsKind::HOLEY_ELEMENTS as i32 == 3) };
            const { assert!(ElementsKind::PACKED_DOUBLE_ELEMENTS as i32 == 4) };
            const { assert!(ElementsKind::HOLEY_DOUBLE_ELEMENTS as i32 == 5) };
            rt::object!(
                normal_sequence = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                TypedCodeAssemblerVariable<Int32T>,
                var_elements_kind = TypedCodeAssemblerVariable::<Int32T>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF as u8 },
                >(
                    self.signed(TNode::from_t_node_uint32_t(self.decode_word32::<{ BIT_FIELD_SHIFT_0 }, {
                        <BitField<ElementsKind, 0, 6>>::MASK_ELEMENTS_KIND
                    }>(TNode::from_t_node_int32_t(
                        self.smi_to_int32(transition_info)
                    )))),
                    self.p().cast()
                )
            );
            // Is the low bit set? If so, we are holey and that is good.
            let fast_elements_kind_holey_mask =
                <BitField<ElementsKind, 0, 6>>::encode::<{ BIT_FIELD_SHIFT_0 }>(ElementsKind::HOLEY_SMI_ELEMENTS)
                    as i32;
            self.goto_if(
                TNode::from_t_node(self.is_set_smi(transition_info, fast_elements_kind_holey_mask)),
                normal_sequence,
                GotoHint::None,
            );
            // Make elements kind holey and update elements kind in the type info.
            var_elements_kind.assign(self.word32_or(var_elements_kind.value(), self.int32_constant(1)));
            self.store_object_field_no_write_barrier_i32::<Smi, { MachineRepresentationOf::<Smi>::VALUE as u8 }>(
                TNode::from_t_node_allocation_site(*allocation_site.deref_mut_2()),
                offset_of!(AllocationSite, transition_info_or_boilerplate) as i32,
                self.smi_or(transition_info, self.smi_constant_i32(fast_elements_kind_holey_mask)),
            );
            self.goto(normal_sequence);
            self.bind(normal_sequence);
            // TODO(ishell): Compute the builtin index dynamically instead of
            // iterating over all expected elements kinds.
            // TODO(ishell): Given that the code above ensures that the elements kind
            // is holey we can skip checking with non-holey elements kinds.
            let last_index = get_sequence_index_from_fast_elements_kind(ElementsKind::TERMINAL_FAST_ELEMENTS_KIND);
            let mut i: i32 = 0;
            while i <= last_index {
                {
                    rt::object!(
                        next = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred)
                    );
                    let kind = get_fast_elements_kind_from_sequence_index(i);
                    self.goto_if_not(
                        TNode::from_t_node(self.word32_equal_word32_t(
                            TNode::from_t_node_int32_t(var_elements_kind.value()),
                            TNode::from_t_node_int32_t(self.int32_constant(kind as i32)),
                        )),
                        next,
                        GotoHint::None,
                    );
                    let callable = CodeFactory::array_single_argument_constructor(self.isolate(), kind, mode);
                    self.tail_call_array_constructor_stub(
                        callable.p(),
                        context,
                        target,
                        TNode::from_t_node_allocation_site(*allocation_site.deref_mut_2()),
                        argc,
                    );
                    self.bind(next);
                }
                i = i.wrapping_add(1);
            }
            // If we reached this point there is a problem.
            self.abort(AbortReason::UnexpectedElementsKindInArrayConstructor);
        }
    }

    pub unsafe fn generate_dispatch_to_array_stub(
        &self,
        context: TNode<Context>,
        target: TNode<JSFunction>,
        argc: TNode<Int32T>,
        mode: AllocationSiteOverrideMode,
        allocation_site: optional_3<TNode<AllocationSite>>,
    ) {
        rt::local!(args = CodeStubArguments::construct_int32_t(self.p().cast(), argc));
        rt::object!(
            check_one_case = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(fallthrough = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        self.goto_if_not(
            TNode::from_t_node(self.int_ptr_equal(
                TNode::from_t_node_int_ptr_t(args.get_length_without_receiver()),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(0)),
            )),
            check_one_case,
            GotoHint::None,
        );
        self.create_array_dispatch_no_argument(context, target, argc, mode, allocation_site);
        self.bind(check_one_case);
        self.goto_if_not(
            TNode::from_t_node(self.int_ptr_equal(
                TNode::from_t_node_int_ptr_t(args.get_length_without_receiver()),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(1)),
            )),
            fallthrough,
            GotoHint::None,
        );
        self.create_array_dispatch_single_argument(context, target, argc, mode, allocation_site);
        self.bind(fallthrough);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayConstructorImplAssembler {
    pub base: ArrayBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(ArrayConstructorImplAssembler, base: ArrayBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl ArrayConstructorImplAssembler {
    pub unsafe fn generate_array_constructor_impl_impl(&self) {
        let target = self.parameter::<JSFunction>(
            ArrayConstructorDescriptorParameterIndices::Target,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_249_VALUE.p() }),
        );
        let new_target = self.parameter::<Object>(
            ArrayConstructorDescriptorParameterIndices::NewTarget,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_47_VALUE.p() }),
        );
        let argc = self.unchecked_parameter(ArrayConstructorDescriptorParameterIndices::ActualArgumentsCount);
        let maybe_allocation_site = self.parameter::<HeapObject>(
            ArrayConstructorDescriptorParameterIndices::AllocationSite,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1113_VALUE.p() }),
        );
        // Initial map for the builtin Array functions should be Map.
        // We should either have undefined or a valid AllocationSite
        // "Enter" the context of the Array function.
        let context = cast!(
            self,
            self.load_object_field(TNode::from_t_node_js_function(target), offset_of!(JSFunction, context) as i32),
            Object,
            Context
        );
        rt::object!(runtime = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::Deferred));
        self.goto_if(
            TNode::from_t_node(self.tagged_not_equal(
                TNode::from_t_node_js_function(target),
                TNode::from_t_node_object(new_target),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_785_VALUE.p() }),
            )),
            runtime,
            GotoHint::None,
        );
        rt::object!(no_info = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        // If the feedback vector is the undefined value call an array constructor
        // that doesn't use AllocationSites.
        self.goto_if(
            TNode::from_t_node(self.is_undefined(
                TNode::from_t_node_heap_object(maybe_allocation_site),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_530_VALUE.p() }),
            )),
            no_info,
            GotoHint::None,
        );
        self.generate_dispatch_to_array_stub(
            context,
            target,
            argc,
            AllocationSiteOverrideMode::DONT_OVERRIDE,
            optional_3::<TNode<AllocationSite>>::from_value_checked_node(Ptr::to(
                &mut self.cast_t_node::<HeapObject>(maybe_allocation_site, Ptr::new(rt::EMPTY.as_ptr())),
            )),
        );
        self.goto(runtime);
        self.bind(no_info);
        self.generate_dispatch_to_array_stub(
            context,
            target,
            argc,
            AllocationSiteOverrideMode::DISABLE_ALLOCATION_SITES,
            optional_3::from_nullopt_t(NULLOPT),
        );
        self.goto(runtime);
        self.bind(runtime);
        self.generate_array_n_arguments_constructor(context, target, new_target, argc, maybe_allocation_site);
    }

    #[inline]
    pub unsafe fn destroy(&self) { ArrayBuiltinsAssembler::destroy(self); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArrayConstructorImpl(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ArrayConstructorImplAssembler::construct(state));
        state.set_initial_debug_information(
            c"ArrayConstructorImpl".p(),
            c"../../src/builtins/builtins-array-gen.cc".p(),
            1931,
        );
        assembler.emit_builtin_prolog(builtin::ArrayConstructorImpl);
        assembler.generate_array_constructor_impl_impl();
    }
}

#[cfg(feature = "builtins")]
impl ArrayConstructorImplAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { ArrayBuiltinsAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayConstructorDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArrayConstructorImplAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayConstructorImplAssembler) { ArrayConstructorImplAssembler::destroy(&*this) }
}

#[cfg(feature = "builtins")]
impl ArrayBuiltinsAssembler {
    pub unsafe fn generate_constructor(
        &self,
        context: TNode<Context>,
        array_function: TNode<JSAnyNotSmi>,
        array_map: TNode<Map>,
        array_size: TNode<Object>,
        allocation_site: TNode<HeapObject>,
        elements_kind: ElementsKind,
        mode: AllocationSiteMode,
    ) {
        rt::object!(ok = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(smi_size = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(
            small_smi_size = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(call_runtime = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::Deferred));
        self.branch_integral_t(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(array_size))),
            smi_size,
            call_runtime,
            BranchHint::None,
        );
        self.bind(smi_size);
        let array_size_smi = cast!(self, array_size, Object, Smi);
        if self.is_fast_packed_elements_kind(elements_kind) {
            rt::object!(abort = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::Deferred));
            self.branch_integral_t(
                TNode::from_t_node(self.smi_equal(array_size_smi, self.smi_constant_i32(0))),
                small_smi_size,
                abort,
                BranchHint::None,
            );
            self.bind(abort);
            let reason = self.smi_constant_abort_reason(AbortReason::AllocatingNonEmptyPackedArray);
            self.tail_call_runtime_with_arg_2::<Smi>(FunctionId::Abort, TNode::from_t_node_context(context), reason);
        } else {
            self.branch_integral_t(
                TNode::from_t_node(self.smi_above_or_equal(
                    array_size_smi,
                    self.smi_constant_i32(JSArray::INITIAL_MAX_FAST_ELEMENT_ARRAY),
                )),
                call_runtime,
                small_smi_size,
                BranchHint::None,
            );
        }
        self.bind(small_smi_size);
        let array: TNode<JSArray> = {
            let mut t = rt::room!(CodeAssemblerCheckedNode<HeapObject, true>);
            self.allocate_js_array_allocation_site(
                elements_kind,
                array_map,
                array_size_smi,
                array_size_smi,
                if matches!(mode, AllocationSiteMode::DONT_TRACK_ALLOCATION_SITE) {
                    optional_3::<TNode<AllocationSite>>::from_nullopt_t(NULLOPT)
                } else {
                    t = self.cast_t_node::<HeapObject>(allocation_site, Ptr::new(rt::EMPTY.as_ptr()));
                    optional_3::<TNode<AllocationSite>>::from_value_checked_node(t.p())
                },
                <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
            )
        };
        self.return_(TNode::from_t_node_js_array(array));
        self.bind(call_runtime);
        self.tail_call_runtime_new_array(
            context,
            TNode::from_t_node_js_any_not_smi(array_function),
            array_size,
            TNode::from_t_node_js_any_not_smi(array_function),
            TNode::from_t_node_heap_object(allocation_site),
        );
    }

    pub unsafe fn generate_array_no_argument_constructor(&self, kind: ElementsKind, mode: AllocationSiteOverrideMode) {
        let native_context = self.load_object_field_as::<NativeContext, MachineTypeOf_2<NativeContext>>(
            self.parameter::<HeapObject>(
                ArrayNoArgumentConstructorDescriptorParameterIndices::Function as i32,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_472_VALUE.p() }),
            ),
            offset_of!(JSFunction, context) as i32,
        );
        let track_allocation_site =
            AllocationSite::should_track(kind) && !matches!(mode, AllocationSiteOverrideMode::DISABLE_ALLOCATION_SITES);
        let allocation_site: optional_3<TNode<AllocationSite>> = if track_allocation_site {
            optional_3::from_value(self.parameter::<AllocationSite>(
                ArrayNoArgumentConstructorDescriptorParameterIndices::AllocationSite as i32,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_427_VALUE.p() }),
            ))
        } else {
            optional_3::<TNode<AllocationSite>>::from_nullopt_t(NULLOPT)
        };
        let array_map = self.load_js_array_elements_map_elements_kind(kind, native_context);
        let array = self.allocate_js_array_int_ptr_t_allocation_site(
            kind,
            array_map,
            self.int_ptr_constant(JSArray::PREALLOCATED_ARRAY_ELEMENTS as isize),
            self.smi_constant_i32(0),
            allocation_site,
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
        );
        self.return_(TNode::from_t_node_js_array(array));
    }

    pub unsafe fn generate_array_single_argument_constructor(
        &self,
        kind: ElementsKind,
        mode: AllocationSiteOverrideMode,
    ) {
        let context = self.parameter::<Context>(
            ArraySingleArgumentConstructorDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1014_VALUE.p() }),
        );
        let function = self.parameter::<JSAnyNotSmi>(
            ArraySingleArgumentConstructorDescriptorParameterIndices::Function as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1193_VALUE.p() }),
        );
        let native_context = cast!(
            self,
            self.load_object_field(TNode::from_t_node_js_any_not_smi(function), offset_of!(JSFunction, context) as i32),
            Object,
            NativeContext
        );
        let array_map = self.load_js_array_elements_map_elements_kind(kind, native_context);
        let mut allocation_site_mode = AllocationSiteMode::DONT_TRACK_ALLOCATION_SITE;
        if matches!(mode, AllocationSiteOverrideMode::DONT_OVERRIDE) {
            allocation_site_mode = if AllocationSite::should_track(kind) {
                AllocationSiteMode::TRACK_ALLOCATION_SITE
            } else {
                AllocationSiteMode::DONT_TRACK_ALLOCATION_SITE
            };
        }
        let array_size = self.parameter::<Object>(
            ArraySingleArgumentConstructorDescriptorParameterIndices::ArraySizeSmiParameter as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1292_VALUE.p() }),
        );
        // allocation_site can be Undefined or an AllocationSite
        let allocation_site = self.parameter::<HeapObject>(
            ArraySingleArgumentConstructorDescriptorParameterIndices::AllocationSite as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_597_VALUE.p() }),
        );
        self.generate_constructor(
            context,
            function,
            array_map,
            array_size,
            allocation_site,
            kind,
            allocation_site_mode,
        );
    }

    pub unsafe fn generate_array_n_arguments_constructor(
        &self,
        context: TNode<Context>,
        target: TNode<JSFunction>,
        new_target: TNode<Object>,
        mut argc: TNode<Int32T>,
        maybe_allocation_site: TNode<HeapObject>,
    ) {
        // Replace incoming JS receiver argument with the target.
        // TODO(ishell): Avoid replacing the target on the stack and just add it
        // as another additional parameter for Runtime::NewArray.
        rt::local!(args = CodeStubArguments::construct_int32_t(self.p().cast(), argc));
        args.set_receiver(TNode::from_t_node_js_function(target));
        // Adjust arguments count for the runtime call:
        // +2 for new_target and maybe_allocation_site.
        argc = self.int32_add(self.truncate_int_ptr_to_int32(args.get_length_with_receiver()), self.int32_constant(2));
        self.tail_call_runtime_int32_t(
            FunctionId::NewArray,
            argc,
            TNode::from_t_node_context(context),
            new_target,
            maybe_allocation_site,
        );
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayNArgumentsConstructorAssembler {
    pub base: ArrayBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(ArrayNArgumentsConstructorAssembler, base: ArrayBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl ArrayNArgumentsConstructorAssembler {
    pub unsafe fn generate_array_n_arguments_constructor_impl(&self) {
        let context = self.parameter::<Context>(
            ArrayNArgumentsConstructorDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_814_VALUE.p() }),
        );
        let target = self.parameter::<JSFunction>(
            ArrayNArgumentsConstructorDescriptorParameterIndices::Function,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1841_VALUE.p() }),
        );
        let argc = self.unchecked_parameter(ArrayNArgumentsConstructorDescriptorParameterIndices::ActualArgumentsCount);
        let maybe_allocation_site = self.parameter::<HeapObject>(
            ArrayNArgumentsConstructorDescriptorParameterIndices::AllocationSite,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_663_VALUE.p() }),
        );
        self.generate_array_n_arguments_constructor(
            context,
            target,
            TNode::from_t_node_js_function(target),
            argc,
            maybe_allocation_site,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { ArrayBuiltinsAssembler::destroy(self); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArrayNArgumentsConstructor(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ArrayNArgumentsConstructorAssembler::construct(state));
        state.set_initial_debug_information(
            c"ArrayNArgumentsConstructor".p(),
            c"../../src/builtins/builtins-array-gen.cc".p(),
            2078,
        );
        assembler.emit_builtin_prolog(builtin::ArrayNArgumentsConstructor);
        assembler.generate_array_n_arguments_constructor_impl();
    }
}

#[cfg(feature = "builtins")]
impl ArrayNArgumentsConstructorAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { ArrayBuiltinsAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayNArgumentsConstructorDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArrayNArgumentsConstructorAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayNArgumentsConstructorAssembler) {
        ArrayNArgumentsConstructorAssembler::destroy(&*this)
    }
}

/// The array_no_argument_constructor builtin family.
#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayNoArgumentConstructorPackedSmiDontOverrideAssembler {
    pub base: ArrayBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(ArrayNoArgumentConstructorPackedSmiDontOverrideAssembler, base: ArrayBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl ArrayNoArgumentConstructorPackedSmiDontOverrideAssembler {
    pub unsafe fn generate_array_no_argument_constructor_packed_smi_dont_override_impl(&self) {
        // The array_no_argument_constructor builtin family.
        self.generate_array_no_argument_constructor(
            ElementsKind::PACKED_SMI_ELEMENTS,
            AllocationSiteOverrideMode::DONT_OVERRIDE,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { ArrayBuiltinsAssembler::destroy(self); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArrayNoArgumentConstructor_PackedSmi_DontOverride(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // The array_no_argument_constructor builtin family.
        rt::object!(assembler = ArrayNoArgumentConstructorPackedSmiDontOverrideAssembler::construct(state));
        state.set_initial_debug_information(
            c"ArrayNoArgumentConstructor_PackedSmi_DontOverride".p(),
            c"../../src/builtins/builtins-array-gen.cc".p(),
            2098,
        );
        assembler.emit_builtin_prolog(builtin::ArrayNoArgumentConstructor_PackedSmi_DontOverride);
        assembler.generate_array_no_argument_constructor_packed_smi_dont_override_impl();
    }
}

#[cfg(feature = "builtins")]
impl ArrayNoArgumentConstructorPackedSmiDontOverrideAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        ArrayBuiltinsAssembler::construct(self, state);
        // The array_no_argument_constructor builtin family.
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArrayNoArgumentConstructorPackedSmiDontOverrideAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayNoArgumentConstructorPackedSmiDontOverrideAssembler) {
        ArrayNoArgumentConstructorPackedSmiDontOverrideAssembler::destroy(&*this)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayNoArgumentConstructorHoleySmiDontOverrideAssembler {
    pub base: ArrayBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(ArrayNoArgumentConstructorHoleySmiDontOverrideAssembler, base: ArrayBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl ArrayNoArgumentConstructorHoleySmiDontOverrideAssembler {
    pub unsafe fn generate_array_no_argument_constructor_holey_smi_dont_override_impl(&self) {
        self.generate_array_no_argument_constructor(
            ElementsKind::HOLEY_SMI_ELEMENTS,
            AllocationSiteOverrideMode::DONT_OVERRIDE,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { ArrayBuiltinsAssembler::destroy(self); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArrayNoArgumentConstructor_HoleySmi_DontOverride(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ArrayNoArgumentConstructorHoleySmiDontOverrideAssembler::construct(state));
        state.set_initial_debug_information(
            c"ArrayNoArgumentConstructor_HoleySmi_DontOverride".p(),
            c"../../src/builtins/builtins-array-gen.cc".p(),
            2100,
        );
        assembler.emit_builtin_prolog(builtin::ArrayNoArgumentConstructor_HoleySmi_DontOverride);
        assembler.generate_array_no_argument_constructor_holey_smi_dont_override_impl();
    }
}

#[cfg(feature = "builtins")]
impl ArrayNoArgumentConstructorHoleySmiDontOverrideAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { ArrayBuiltinsAssembler::construct(self, state); }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArrayNoArgumentConstructorHoleySmiDontOverrideAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayNoArgumentConstructorHoleySmiDontOverrideAssembler) {
        ArrayNoArgumentConstructorHoleySmiDontOverrideAssembler::destroy(&*this)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayNoArgumentConstructorPackedDontOverrideAssembler {
    pub base: ArrayBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(ArrayNoArgumentConstructorPackedDontOverrideAssembler, base: ArrayBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl ArrayNoArgumentConstructorPackedDontOverrideAssembler {
    pub unsafe fn generate_array_no_argument_constructor_packed_dont_override_impl(&self) {
        self.generate_array_no_argument_constructor(
            ElementsKind::PACKED_ELEMENTS,
            AllocationSiteOverrideMode::DONT_OVERRIDE,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { ArrayBuiltinsAssembler::destroy(self); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArrayNoArgumentConstructor_Packed_DontOverride(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ArrayNoArgumentConstructorPackedDontOverrideAssembler::construct(state));
        state.set_initial_debug_information(
            c"ArrayNoArgumentConstructor_Packed_DontOverride".p(),
            c"../../src/builtins/builtins-array-gen.cc".p(),
            2102,
        );
        assembler.emit_builtin_prolog(builtin::ArrayNoArgumentConstructor_Packed_DontOverride);
        assembler.generate_array_no_argument_constructor_packed_dont_override_impl();
    }
}

#[cfg(feature = "builtins")]
impl ArrayNoArgumentConstructorPackedDontOverrideAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { ArrayBuiltinsAssembler::construct(self, state); }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArrayNoArgumentConstructorPackedDontOverrideAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayNoArgumentConstructorPackedDontOverrideAssembler) {
        ArrayNoArgumentConstructorPackedDontOverrideAssembler::destroy(&*this)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayNoArgumentConstructorPackedDoubleDontOverrideAssembler {
    pub base: ArrayBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(ArrayNoArgumentConstructorPackedDoubleDontOverrideAssembler, base: ArrayBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl ArrayNoArgumentConstructorPackedDoubleDontOverrideAssembler {
    pub unsafe fn generate_array_no_argument_constructor_packed_double_dont_override_impl(&self) {
        self.generate_array_no_argument_constructor(
            ElementsKind::PACKED_DOUBLE_ELEMENTS,
            AllocationSiteOverrideMode::DONT_OVERRIDE,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { ArrayBuiltinsAssembler::destroy(self); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArrayNoArgumentConstructor_PackedDouble_DontOverride(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ArrayNoArgumentConstructorPackedDoubleDontOverrideAssembler::construct(state));
        state.set_initial_debug_information(
            c"ArrayNoArgumentConstructor_PackedDouble_DontOverride".p(),
            c"../../src/builtins/builtins-array-gen.cc".p(),
            2104,
        );
        assembler.emit_builtin_prolog(builtin::ArrayNoArgumentConstructor_PackedDouble_DontOverride);
        assembler.generate_array_no_argument_constructor_packed_double_dont_override_impl();
    }
}

#[cfg(feature = "builtins")]
impl ArrayNoArgumentConstructorPackedDoubleDontOverrideAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { ArrayBuiltinsAssembler::construct(self, state); }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArrayNoArgumentConstructorPackedDoubleDontOverrideAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayNoArgumentConstructorPackedDoubleDontOverrideAssembler) {
        ArrayNoArgumentConstructorPackedDoubleDontOverrideAssembler::destroy(&*this)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayNoArgumentConstructorHoleyDoubleDontOverrideAssembler {
    pub base: ArrayBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(ArrayNoArgumentConstructorHoleyDoubleDontOverrideAssembler, base: ArrayBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl ArrayNoArgumentConstructorHoleyDoubleDontOverrideAssembler {
    pub unsafe fn generate_array_no_argument_constructor_holey_double_dont_override_impl(&self) {
        self.generate_array_no_argument_constructor(
            ElementsKind::HOLEY_DOUBLE_ELEMENTS,
            AllocationSiteOverrideMode::DONT_OVERRIDE,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { ArrayBuiltinsAssembler::destroy(self); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArrayNoArgumentConstructor_HoleyDouble_DontOverride(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ArrayNoArgumentConstructorHoleyDoubleDontOverrideAssembler::construct(state));
        state.set_initial_debug_information(
            c"ArrayNoArgumentConstructor_HoleyDouble_DontOverride".p(),
            c"../../src/builtins/builtins-array-gen.cc".p(),
            2106,
        );
        assembler.emit_builtin_prolog(builtin::ArrayNoArgumentConstructor_HoleyDouble_DontOverride);
        assembler.generate_array_no_argument_constructor_holey_double_dont_override_impl();
    }
}

#[cfg(feature = "builtins")]
impl ArrayNoArgumentConstructorHoleyDoubleDontOverrideAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { ArrayBuiltinsAssembler::construct(self, state); }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArrayNoArgumentConstructorHoleyDoubleDontOverrideAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayNoArgumentConstructorHoleyDoubleDontOverrideAssembler) {
        ArrayNoArgumentConstructorHoleyDoubleDontOverrideAssembler::destroy(&*this)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayNoArgumentConstructorPackedSmiDisableAllocationSitesAssembler {
    pub base: ArrayBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(ArrayNoArgumentConstructorPackedSmiDisableAllocationSitesAssembler, base: ArrayBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl ArrayNoArgumentConstructorPackedSmiDisableAllocationSitesAssembler {
    pub unsafe fn generate_array_no_argument_constructor_packed_smi_disable_allocation_sites_impl(&self) {
        self.generate_array_no_argument_constructor(
            ElementsKind::PACKED_SMI_ELEMENTS,
            AllocationSiteOverrideMode::DISABLE_ALLOCATION_SITES,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { ArrayBuiltinsAssembler::destroy(self); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArrayNoArgumentConstructor_PackedSmi_DisableAllocationSites(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ArrayNoArgumentConstructorPackedSmiDisableAllocationSitesAssembler::construct(state));
        state.set_initial_debug_information(
            c"ArrayNoArgumentConstructor_PackedSmi_DisableAllocationSites".p(),
            c"../../src/builtins/builtins-array-gen.cc".p(),
            2108,
        );
        assembler.emit_builtin_prolog(builtin::ArrayNoArgumentConstructor_PackedSmi_DisableAllocationSites);
        assembler.generate_array_no_argument_constructor_packed_smi_disable_allocation_sites_impl();
    }
}

#[cfg(feature = "builtins")]
impl ArrayNoArgumentConstructorPackedSmiDisableAllocationSitesAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { ArrayBuiltinsAssembler::construct(self, state); }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArrayNoArgumentConstructorPackedSmiDisableAllocationSitesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayNoArgumentConstructorPackedSmiDisableAllocationSitesAssembler) {
        ArrayNoArgumentConstructorPackedSmiDisableAllocationSitesAssembler::destroy(&*this)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayNoArgumentConstructorHoleySmiDisableAllocationSitesAssembler {
    pub base: ArrayBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(ArrayNoArgumentConstructorHoleySmiDisableAllocationSitesAssembler, base: ArrayBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl ArrayNoArgumentConstructorHoleySmiDisableAllocationSitesAssembler {
    pub unsafe fn generate_array_no_argument_constructor_holey_smi_disable_allocation_sites_impl(&self) {
        self.generate_array_no_argument_constructor(
            ElementsKind::HOLEY_SMI_ELEMENTS,
            AllocationSiteOverrideMode::DISABLE_ALLOCATION_SITES,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { ArrayBuiltinsAssembler::destroy(self); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArrayNoArgumentConstructor_HoleySmi_DisableAllocationSites(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ArrayNoArgumentConstructorHoleySmiDisableAllocationSitesAssembler::construct(state));
        state.set_initial_debug_information(
            c"ArrayNoArgumentConstructor_HoleySmi_DisableAllocationSites".p(),
            c"../../src/builtins/builtins-array-gen.cc".p(),
            2110,
        );
        assembler.emit_builtin_prolog(builtin::ArrayNoArgumentConstructor_HoleySmi_DisableAllocationSites);
        assembler.generate_array_no_argument_constructor_holey_smi_disable_allocation_sites_impl();
    }
}

#[cfg(feature = "builtins")]
impl ArrayNoArgumentConstructorHoleySmiDisableAllocationSitesAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { ArrayBuiltinsAssembler::construct(self, state); }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArrayNoArgumentConstructorHoleySmiDisableAllocationSitesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayNoArgumentConstructorHoleySmiDisableAllocationSitesAssembler) {
        ArrayNoArgumentConstructorHoleySmiDisableAllocationSitesAssembler::destroy(&*this)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayNoArgumentConstructorPackedDisableAllocationSitesAssembler {
    pub base: ArrayBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(ArrayNoArgumentConstructorPackedDisableAllocationSitesAssembler, base: ArrayBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl ArrayNoArgumentConstructorPackedDisableAllocationSitesAssembler {
    pub unsafe fn generate_array_no_argument_constructor_packed_disable_allocation_sites_impl(&self) {
        self.generate_array_no_argument_constructor(
            ElementsKind::PACKED_ELEMENTS,
            AllocationSiteOverrideMode::DISABLE_ALLOCATION_SITES,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { ArrayBuiltinsAssembler::destroy(self); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArrayNoArgumentConstructor_Packed_DisableAllocationSites(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ArrayNoArgumentConstructorPackedDisableAllocationSitesAssembler::construct(state));
        state.set_initial_debug_information(
            c"ArrayNoArgumentConstructor_Packed_DisableAllocationSites".p(),
            c"../../src/builtins/builtins-array-gen.cc".p(),
            2112,
        );
        assembler.emit_builtin_prolog(builtin::ArrayNoArgumentConstructor_Packed_DisableAllocationSites);
        assembler.generate_array_no_argument_constructor_packed_disable_allocation_sites_impl();
    }
}

#[cfg(feature = "builtins")]
impl ArrayNoArgumentConstructorPackedDisableAllocationSitesAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { ArrayBuiltinsAssembler::construct(self, state); }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArrayNoArgumentConstructorPackedDisableAllocationSitesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayNoArgumentConstructorPackedDisableAllocationSitesAssembler) {
        ArrayNoArgumentConstructorPackedDisableAllocationSitesAssembler::destroy(&*this)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayNoArgumentConstructorHoleyDisableAllocationSitesAssembler {
    pub base: ArrayBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(ArrayNoArgumentConstructorHoleyDisableAllocationSitesAssembler, base: ArrayBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl ArrayNoArgumentConstructorHoleyDisableAllocationSitesAssembler {
    pub unsafe fn generate_array_no_argument_constructor_holey_disable_allocation_sites_impl(&self) {
        self.generate_array_no_argument_constructor(
            ElementsKind::HOLEY_ELEMENTS,
            AllocationSiteOverrideMode::DISABLE_ALLOCATION_SITES,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { ArrayBuiltinsAssembler::destroy(self); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArrayNoArgumentConstructor_Holey_DisableAllocationSites(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ArrayNoArgumentConstructorHoleyDisableAllocationSitesAssembler::construct(state));
        state.set_initial_debug_information(
            c"ArrayNoArgumentConstructor_Holey_DisableAllocationSites".p(),
            c"../../src/builtins/builtins-array-gen.cc".p(),
            2114,
        );
        assembler.emit_builtin_prolog(builtin::ArrayNoArgumentConstructor_Holey_DisableAllocationSites);
        assembler.generate_array_no_argument_constructor_holey_disable_allocation_sites_impl();
    }
}

#[cfg(feature = "builtins")]
impl ArrayNoArgumentConstructorHoleyDisableAllocationSitesAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { ArrayBuiltinsAssembler::construct(self, state); }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArrayNoArgumentConstructorHoleyDisableAllocationSitesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayNoArgumentConstructorHoleyDisableAllocationSitesAssembler) {
        ArrayNoArgumentConstructorHoleyDisableAllocationSitesAssembler::destroy(&*this)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayNoArgumentConstructorPackedDoubleDisableAllocationSitesAssembler {
    pub base: ArrayBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(ArrayNoArgumentConstructorPackedDoubleDisableAllocationSitesAssembler, base: ArrayBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl ArrayNoArgumentConstructorPackedDoubleDisableAllocationSitesAssembler {
    pub unsafe fn generate_array_no_argument_constructor_packed_double_disable_allocation_sites_impl(&self) {
        self.generate_array_no_argument_constructor(
            ElementsKind::PACKED_DOUBLE_ELEMENTS,
            AllocationSiteOverrideMode::DISABLE_ALLOCATION_SITES,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { ArrayBuiltinsAssembler::destroy(self); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArrayNoArgumentConstructor_PackedDouble_DisableAllocationSites(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(
            assembler = ArrayNoArgumentConstructorPackedDoubleDisableAllocationSitesAssembler::construct(state)
        );
        state.set_initial_debug_information(
            c"ArrayNoArgumentConstructor_PackedDouble_DisableAllocationSites".p(),
            c"../../src/builtins/builtins-array-gen.cc".p(),
            2116,
        );
        assembler.emit_builtin_prolog(builtin::ArrayNoArgumentConstructor_PackedDouble_DisableAllocationSites);
        assembler.generate_array_no_argument_constructor_packed_double_disable_allocation_sites_impl();
    }
}

#[cfg(feature = "builtins")]
impl ArrayNoArgumentConstructorPackedDoubleDisableAllocationSitesAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { ArrayBuiltinsAssembler::construct(self, state); }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArrayNoArgumentConstructorPackedDoubleDisableAllocationSitesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayNoArgumentConstructorPackedDoubleDisableAllocationSitesAssembler) {
        ArrayNoArgumentConstructorPackedDoubleDisableAllocationSitesAssembler::destroy(&*this)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayNoArgumentConstructorHoleyDoubleDisableAllocationSitesAssembler {
    pub base: ArrayBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(ArrayNoArgumentConstructorHoleyDoubleDisableAllocationSitesAssembler, base: ArrayBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl ArrayNoArgumentConstructorHoleyDoubleDisableAllocationSitesAssembler {
    pub unsafe fn generate_array_no_argument_constructor_holey_double_disable_allocation_sites_impl(&self) {
        self.generate_array_no_argument_constructor(
            ElementsKind::HOLEY_DOUBLE_ELEMENTS,
            AllocationSiteOverrideMode::DISABLE_ALLOCATION_SITES,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { ArrayBuiltinsAssembler::destroy(self); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArrayNoArgumentConstructor_HoleyDouble_DisableAllocationSites(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ArrayNoArgumentConstructorHoleyDoubleDisableAllocationSitesAssembler::construct(state));
        state.set_initial_debug_information(
            c"ArrayNoArgumentConstructor_HoleyDouble_DisableAllocationSites".p(),
            c"../../src/builtins/builtins-array-gen.cc".p(),
            2118,
        );
        assembler.emit_builtin_prolog(builtin::ArrayNoArgumentConstructor_HoleyDouble_DisableAllocationSites);
        assembler.generate_array_no_argument_constructor_holey_double_disable_allocation_sites_impl();
    }
}

#[cfg(feature = "builtins")]
impl ArrayNoArgumentConstructorHoleyDoubleDisableAllocationSitesAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { ArrayBuiltinsAssembler::construct(self, state); }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArrayNoArgumentConstructorHoleyDoubleDisableAllocationSitesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayNoArgumentConstructorHoleyDoubleDisableAllocationSitesAssembler) {
        ArrayNoArgumentConstructorHoleyDoubleDisableAllocationSitesAssembler::destroy(&*this)
    }
}

/// The array_single_argument_constructor builtin family.
#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArraySingleArgumentConstructorPackedSmiDontOverrideAssembler {
    pub base: ArrayBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(ArraySingleArgumentConstructorPackedSmiDontOverrideAssembler, base: ArrayBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl ArraySingleArgumentConstructorPackedSmiDontOverrideAssembler {
    pub unsafe fn generate_array_single_argument_constructor_packed_smi_dont_override_impl(&self) {
        // The array_single_argument_constructor builtin family.
        self.generate_array_single_argument_constructor(
            ElementsKind::PACKED_SMI_ELEMENTS,
            AllocationSiteOverrideMode::DONT_OVERRIDE,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { ArrayBuiltinsAssembler::destroy(self); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArraySingleArgumentConstructor_PackedSmi_DontOverride(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // The array_single_argument_constructor builtin family.
        rt::object!(assembler = ArraySingleArgumentConstructorPackedSmiDontOverrideAssembler::construct(state));
        state.set_initial_debug_information(
            c"ArraySingleArgumentConstructor_PackedSmi_DontOverride".p(),
            c"../../src/builtins/builtins-array-gen.cc".p(),
            2122,
        );
        assembler.emit_builtin_prolog(builtin::ArraySingleArgumentConstructor_PackedSmi_DontOverride);
        assembler.generate_array_single_argument_constructor_packed_smi_dont_override_impl();
    }
}

#[cfg(feature = "builtins")]
impl ArraySingleArgumentConstructorPackedSmiDontOverrideAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        ArrayBuiltinsAssembler::construct(self, state);
        // The array_single_argument_constructor builtin family.
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArraySingleArgumentConstructorPackedSmiDontOverrideAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArraySingleArgumentConstructorPackedSmiDontOverrideAssembler) {
        ArraySingleArgumentConstructorPackedSmiDontOverrideAssembler::destroy(&*this)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArraySingleArgumentConstructorHoleySmiDontOverrideAssembler {
    pub base: ArrayBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(ArraySingleArgumentConstructorHoleySmiDontOverrideAssembler, base: ArrayBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl ArraySingleArgumentConstructorHoleySmiDontOverrideAssembler {
    pub unsafe fn generate_array_single_argument_constructor_holey_smi_dont_override_impl(&self) {
        self.generate_array_single_argument_constructor(
            ElementsKind::HOLEY_SMI_ELEMENTS,
            AllocationSiteOverrideMode::DONT_OVERRIDE,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { ArrayBuiltinsAssembler::destroy(self); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArraySingleArgumentConstructor_HoleySmi_DontOverride(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ArraySingleArgumentConstructorHoleySmiDontOverrideAssembler::construct(state));
        state.set_initial_debug_information(
            c"ArraySingleArgumentConstructor_HoleySmi_DontOverride".p(),
            c"../../src/builtins/builtins-array-gen.cc".p(),
            2124,
        );
        assembler.emit_builtin_prolog(builtin::ArraySingleArgumentConstructor_HoleySmi_DontOverride);
        assembler.generate_array_single_argument_constructor_holey_smi_dont_override_impl();
    }
}

#[cfg(feature = "builtins")]
impl ArraySingleArgumentConstructorHoleySmiDontOverrideAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { ArrayBuiltinsAssembler::construct(self, state); }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArraySingleArgumentConstructorHoleySmiDontOverrideAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArraySingleArgumentConstructorHoleySmiDontOverrideAssembler) {
        ArraySingleArgumentConstructorHoleySmiDontOverrideAssembler::destroy(&*this)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArraySingleArgumentConstructorPackedDontOverrideAssembler {
    pub base: ArrayBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(ArraySingleArgumentConstructorPackedDontOverrideAssembler, base: ArrayBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl ArraySingleArgumentConstructorPackedDontOverrideAssembler {
    pub unsafe fn generate_array_single_argument_constructor_packed_dont_override_impl(&self) {
        self.generate_array_single_argument_constructor(
            ElementsKind::PACKED_ELEMENTS,
            AllocationSiteOverrideMode::DONT_OVERRIDE,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { ArrayBuiltinsAssembler::destroy(self); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArraySingleArgumentConstructor_Packed_DontOverride(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ArraySingleArgumentConstructorPackedDontOverrideAssembler::construct(state));
        state.set_initial_debug_information(
            c"ArraySingleArgumentConstructor_Packed_DontOverride".p(),
            c"../../src/builtins/builtins-array-gen.cc".p(),
            2126,
        );
        assembler.emit_builtin_prolog(builtin::ArraySingleArgumentConstructor_Packed_DontOverride);
        assembler.generate_array_single_argument_constructor_packed_dont_override_impl();
    }
}

#[cfg(feature = "builtins")]
impl ArraySingleArgumentConstructorPackedDontOverrideAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { ArrayBuiltinsAssembler::construct(self, state); }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArraySingleArgumentConstructorPackedDontOverrideAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArraySingleArgumentConstructorPackedDontOverrideAssembler) {
        ArraySingleArgumentConstructorPackedDontOverrideAssembler::destroy(&*this)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArraySingleArgumentConstructorPackedDoubleDontOverrideAssembler {
    pub base: ArrayBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(ArraySingleArgumentConstructorPackedDoubleDontOverrideAssembler, base: ArrayBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl ArraySingleArgumentConstructorPackedDoubleDontOverrideAssembler {
    pub unsafe fn generate_array_single_argument_constructor_packed_double_dont_override_impl(&self) {
        self.generate_array_single_argument_constructor(
            ElementsKind::PACKED_DOUBLE_ELEMENTS,
            AllocationSiteOverrideMode::DONT_OVERRIDE,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { ArrayBuiltinsAssembler::destroy(self); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArraySingleArgumentConstructor_PackedDouble_DontOverride(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ArraySingleArgumentConstructorPackedDoubleDontOverrideAssembler::construct(state));
        state.set_initial_debug_information(
            c"ArraySingleArgumentConstructor_PackedDouble_DontOverride".p(),
            c"../../src/builtins/builtins-array-gen.cc".p(),
            2128,
        );
        assembler.emit_builtin_prolog(builtin::ArraySingleArgumentConstructor_PackedDouble_DontOverride);
        assembler.generate_array_single_argument_constructor_packed_double_dont_override_impl();
    }
}

#[cfg(feature = "builtins")]
impl ArraySingleArgumentConstructorPackedDoubleDontOverrideAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { ArrayBuiltinsAssembler::construct(self, state); }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArraySingleArgumentConstructorPackedDoubleDontOverrideAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArraySingleArgumentConstructorPackedDoubleDontOverrideAssembler) {
        ArraySingleArgumentConstructorPackedDoubleDontOverrideAssembler::destroy(&*this)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArraySingleArgumentConstructorHoleyDoubleDontOverrideAssembler {
    pub base: ArrayBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(ArraySingleArgumentConstructorHoleyDoubleDontOverrideAssembler, base: ArrayBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl ArraySingleArgumentConstructorHoleyDoubleDontOverrideAssembler {
    pub unsafe fn generate_array_single_argument_constructor_holey_double_dont_override_impl(&self) {
        self.generate_array_single_argument_constructor(
            ElementsKind::HOLEY_DOUBLE_ELEMENTS,
            AllocationSiteOverrideMode::DONT_OVERRIDE,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { ArrayBuiltinsAssembler::destroy(self); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArraySingleArgumentConstructor_HoleyDouble_DontOverride(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ArraySingleArgumentConstructorHoleyDoubleDontOverrideAssembler::construct(state));
        state.set_initial_debug_information(
            c"ArraySingleArgumentConstructor_HoleyDouble_DontOverride".p(),
            c"../../src/builtins/builtins-array-gen.cc".p(),
            2130,
        );
        assembler.emit_builtin_prolog(builtin::ArraySingleArgumentConstructor_HoleyDouble_DontOverride);
        assembler.generate_array_single_argument_constructor_holey_double_dont_override_impl();
    }
}

#[cfg(feature = "builtins")]
impl ArraySingleArgumentConstructorHoleyDoubleDontOverrideAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { ArrayBuiltinsAssembler::construct(self, state); }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArraySingleArgumentConstructorHoleyDoubleDontOverrideAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArraySingleArgumentConstructorHoleyDoubleDontOverrideAssembler) {
        ArraySingleArgumentConstructorHoleyDoubleDontOverrideAssembler::destroy(&*this)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArraySingleArgumentConstructorPackedSmiDisableAllocationSitesAssembler {
    pub base: ArrayBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(ArraySingleArgumentConstructorPackedSmiDisableAllocationSitesAssembler, base: ArrayBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl ArraySingleArgumentConstructorPackedSmiDisableAllocationSitesAssembler {
    pub unsafe fn generate_array_single_argument_constructor_packed_smi_disable_allocation_sites_impl(&self) {
        self.generate_array_single_argument_constructor(
            ElementsKind::PACKED_SMI_ELEMENTS,
            AllocationSiteOverrideMode::DISABLE_ALLOCATION_SITES,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { ArrayBuiltinsAssembler::destroy(self); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArraySingleArgumentConstructor_PackedSmi_DisableAllocationSites(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(
            assembler = ArraySingleArgumentConstructorPackedSmiDisableAllocationSitesAssembler::construct(state)
        );
        state.set_initial_debug_information(
            c"ArraySingleArgumentConstructor_PackedSmi_DisableAllocationSites".p(),
            c"../../src/builtins/builtins-array-gen.cc".p(),
            2132,
        );
        assembler.emit_builtin_prolog(builtin::ArraySingleArgumentConstructor_PackedSmi_DisableAllocationSites);
        assembler.generate_array_single_argument_constructor_packed_smi_disable_allocation_sites_impl();
    }
}

#[cfg(feature = "builtins")]
impl ArraySingleArgumentConstructorPackedSmiDisableAllocationSitesAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { ArrayBuiltinsAssembler::construct(self, state); }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArraySingleArgumentConstructorPackedSmiDisableAllocationSitesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArraySingleArgumentConstructorPackedSmiDisableAllocationSitesAssembler) {
        ArraySingleArgumentConstructorPackedSmiDisableAllocationSitesAssembler::destroy(&*this)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArraySingleArgumentConstructorHoleySmiDisableAllocationSitesAssembler {
    pub base: ArrayBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(ArraySingleArgumentConstructorHoleySmiDisableAllocationSitesAssembler, base: ArrayBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl ArraySingleArgumentConstructorHoleySmiDisableAllocationSitesAssembler {
    pub unsafe fn generate_array_single_argument_constructor_holey_smi_disable_allocation_sites_impl(&self) {
        self.generate_array_single_argument_constructor(
            ElementsKind::HOLEY_SMI_ELEMENTS,
            AllocationSiteOverrideMode::DISABLE_ALLOCATION_SITES,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { ArrayBuiltinsAssembler::destroy(self); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArraySingleArgumentConstructor_HoleySmi_DisableAllocationSites(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(
            assembler = ArraySingleArgumentConstructorHoleySmiDisableAllocationSitesAssembler::construct(state)
        );
        state.set_initial_debug_information(
            c"ArraySingleArgumentConstructor_HoleySmi_DisableAllocationSites".p(),
            c"../../src/builtins/builtins-array-gen.cc".p(),
            2134,
        );
        assembler.emit_builtin_prolog(builtin::ArraySingleArgumentConstructor_HoleySmi_DisableAllocationSites);
        assembler.generate_array_single_argument_constructor_holey_smi_disable_allocation_sites_impl();
    }
}

#[cfg(feature = "builtins")]
impl ArraySingleArgumentConstructorHoleySmiDisableAllocationSitesAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { ArrayBuiltinsAssembler::construct(self, state); }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArraySingleArgumentConstructorHoleySmiDisableAllocationSitesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArraySingleArgumentConstructorHoleySmiDisableAllocationSitesAssembler) {
        ArraySingleArgumentConstructorHoleySmiDisableAllocationSitesAssembler::destroy(&*this)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArraySingleArgumentConstructorPackedDisableAllocationSitesAssembler {
    pub base: ArrayBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(ArraySingleArgumentConstructorPackedDisableAllocationSitesAssembler, base: ArrayBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl ArraySingleArgumentConstructorPackedDisableAllocationSitesAssembler {
    pub unsafe fn generate_array_single_argument_constructor_packed_disable_allocation_sites_impl(&self) {
        self.generate_array_single_argument_constructor(
            ElementsKind::PACKED_ELEMENTS,
            AllocationSiteOverrideMode::DISABLE_ALLOCATION_SITES,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { ArrayBuiltinsAssembler::destroy(self); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArraySingleArgumentConstructor_Packed_DisableAllocationSites(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ArraySingleArgumentConstructorPackedDisableAllocationSitesAssembler::construct(state));
        state.set_initial_debug_information(
            c"ArraySingleArgumentConstructor_Packed_DisableAllocationSites".p(),
            c"../../src/builtins/builtins-array-gen.cc".p(),
            2136,
        );
        assembler.emit_builtin_prolog(builtin::ArraySingleArgumentConstructor_Packed_DisableAllocationSites);
        assembler.generate_array_single_argument_constructor_packed_disable_allocation_sites_impl();
    }
}

#[cfg(feature = "builtins")]
impl ArraySingleArgumentConstructorPackedDisableAllocationSitesAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { ArrayBuiltinsAssembler::construct(self, state); }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArraySingleArgumentConstructorPackedDisableAllocationSitesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArraySingleArgumentConstructorPackedDisableAllocationSitesAssembler) {
        ArraySingleArgumentConstructorPackedDisableAllocationSitesAssembler::destroy(&*this)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArraySingleArgumentConstructorHoleyDisableAllocationSitesAssembler {
    pub base: ArrayBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(ArraySingleArgumentConstructorHoleyDisableAllocationSitesAssembler, base: ArrayBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl ArraySingleArgumentConstructorHoleyDisableAllocationSitesAssembler {
    pub unsafe fn generate_array_single_argument_constructor_holey_disable_allocation_sites_impl(&self) {
        self.generate_array_single_argument_constructor(
            ElementsKind::HOLEY_ELEMENTS,
            AllocationSiteOverrideMode::DISABLE_ALLOCATION_SITES,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { ArrayBuiltinsAssembler::destroy(self); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArraySingleArgumentConstructor_Holey_DisableAllocationSites(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ArraySingleArgumentConstructorHoleyDisableAllocationSitesAssembler::construct(state));
        state.set_initial_debug_information(
            c"ArraySingleArgumentConstructor_Holey_DisableAllocationSites".p(),
            c"../../src/builtins/builtins-array-gen.cc".p(),
            2138,
        );
        assembler.emit_builtin_prolog(builtin::ArraySingleArgumentConstructor_Holey_DisableAllocationSites);
        assembler.generate_array_single_argument_constructor_holey_disable_allocation_sites_impl();
    }
}

#[cfg(feature = "builtins")]
impl ArraySingleArgumentConstructorHoleyDisableAllocationSitesAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { ArrayBuiltinsAssembler::construct(self, state); }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArraySingleArgumentConstructorHoleyDisableAllocationSitesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArraySingleArgumentConstructorHoleyDisableAllocationSitesAssembler) {
        ArraySingleArgumentConstructorHoleyDisableAllocationSitesAssembler::destroy(&*this)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArraySingleArgumentConstructorPackedDoubleDisableAllocationSitesAssembler {
    pub base: ArrayBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(ArraySingleArgumentConstructorPackedDoubleDisableAllocationSitesAssembler, base: ArrayBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl ArraySingleArgumentConstructorPackedDoubleDisableAllocationSitesAssembler {
    pub unsafe fn generate_array_single_argument_constructor_packed_double_disable_allocation_sites_impl(&self) {
        self.generate_array_single_argument_constructor(
            ElementsKind::PACKED_DOUBLE_ELEMENTS,
            AllocationSiteOverrideMode::DISABLE_ALLOCATION_SITES,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { ArrayBuiltinsAssembler::destroy(self); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArraySingleArgumentConstructor_PackedDouble_DisableAllocationSites(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(
            assembler = ArraySingleArgumentConstructorPackedDoubleDisableAllocationSitesAssembler::construct(state)
        );
        state.set_initial_debug_information(
            c"ArraySingleArgumentConstructor_PackedDouble_DisableAllocationSites".p(),
            c"../../src/builtins/builtins-array-gen.cc".p(),
            2140,
        );
        assembler.emit_builtin_prolog(builtin::ArraySingleArgumentConstructor_PackedDouble_DisableAllocationSites);
        assembler.generate_array_single_argument_constructor_packed_double_disable_allocation_sites_impl();
    }
}

#[cfg(feature = "builtins")]
impl ArraySingleArgumentConstructorPackedDoubleDisableAllocationSitesAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { ArrayBuiltinsAssembler::construct(self, state); }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArraySingleArgumentConstructorPackedDoubleDisableAllocationSitesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArraySingleArgumentConstructorPackedDoubleDisableAllocationSitesAssembler) {
        ArraySingleArgumentConstructorPackedDoubleDisableAllocationSitesAssembler::destroy(&*this)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArraySingleArgumentConstructorHoleyDoubleDisableAllocationSitesAssembler {
    pub base: ArrayBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(ArraySingleArgumentConstructorHoleyDoubleDisableAllocationSitesAssembler, base: ArrayBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl ArraySingleArgumentConstructorHoleyDoubleDisableAllocationSitesAssembler {
    pub unsafe fn generate_array_single_argument_constructor_holey_double_disable_allocation_sites_impl(&self) {
        self.generate_array_single_argument_constructor(
            ElementsKind::HOLEY_DOUBLE_ELEMENTS,
            AllocationSiteOverrideMode::DISABLE_ALLOCATION_SITES,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { ArrayBuiltinsAssembler::destroy(self); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArraySingleArgumentConstructor_HoleyDouble_DisableAllocationSites(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(
            assembler = ArraySingleArgumentConstructorHoleyDoubleDisableAllocationSitesAssembler::construct(state)
        );
        state.set_initial_debug_information(
            c"ArraySingleArgumentConstructor_HoleyDouble_DisableAllocationSites".p(),
            c"../../src/builtins/builtins-array-gen.cc".p(),
            2142,
        );
        assembler.emit_builtin_prolog(builtin::ArraySingleArgumentConstructor_HoleyDouble_DisableAllocationSites);
        assembler.generate_array_single_argument_constructor_holey_double_disable_allocation_sites_impl();
    }
}

#[cfg(feature = "builtins")]
impl ArraySingleArgumentConstructorHoleyDoubleDisableAllocationSitesAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { ArrayBuiltinsAssembler::construct(self, state); }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArraySingleArgumentConstructorHoleyDoubleDisableAllocationSitesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArraySingleArgumentConstructorHoleyDoubleDisableAllocationSitesAssembler) {
        ArraySingleArgumentConstructorHoleyDoubleDisableAllocationSitesAssembler::destroy(&*this)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlowBoilerplateCloneAssembler {
    pub base: CodeStubAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(SlowBoilerplateCloneAssembler, base: CodeStubAssembler);

#[cfg(feature = "builtins")]
impl SlowBoilerplateCloneAssembler {
    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    /// If `item` is an object or an array, deep-clone it and jump to `cloned`.
    #[inline]
    pub unsafe fn clone_if_object_or_array(
        &self,
        item: TNode<Object>,
        clone: Ptr<TypedCodeAssemblerVariable<Object>>,
        current_allocation_site: Ptr<TypedCodeAssemblerVariable<Object>>,
        context: TNode<Context>,
        cloned: Ptr<CodeAssemblerLabel>,
        not_cloned: Ptr<CodeAssemblerLabel>,
        bailout: Ptr<CodeAssemblerLabel>,
    ) {
        rt::object!(
            is_object = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                current_allocation_site.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            is_array = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                current_allocation_site.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(item))),
            not_cloned,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.is_js_array(cast!(self, item, Object, HeapObject))),
            is_array,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.is_js_object(cast!(self, item, Object, HeapObject))),
            is_object,
            GotoHint::None,
        );
        self.goto(not_cloned);
        self.bind(is_array);
        // Consume the next AllocationSite. All objects inside this array, as well
        // as all sibling objects (until a new array is encountered) will use this
        // AllocationSite. E.g., in [1, 2, {a: 3}, [4, 5], {b: 6}], the object {a:
        // 3} uses the topmost AllocationSite, and the object {b: 6} uses the
        // AllocationSite of [4, 5].
        current_allocation_site.assign(self.load_nested_allocation_site(cast!(
            self,
            current_allocation_site.value(),
            Object,
            AllocationSite
        )));
        // Ensure we're consuming the AllocationSites in the correct order.
        let clone_and_next_allocation_site = self.call_builtin_with_2_args::<PairT<Object, Object>, Object, Object>(
            builtin::CreateArrayFromSlowBoilerplateHelper,
            TNode::from_t_node_context(context),
            current_allocation_site.value(),
            item,
        );
        clone.assign(self.projection::<0, Object, Object, Object>(clone_and_next_allocation_site));
        self.goto_if(
            TNode::from_t_node(self.is_undefined(
                clone.value(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_353_VALUE.p() }),
            )),
            bailout,
            GotoHint::None,
        );
        current_allocation_site.assign(self.projection::<1, Object, Object, Object>(clone_and_next_allocation_site));
        self.goto(cloned);
        self.bind(is_object);
        let clone_and_next_allocation_site = self.call_builtin_with_2_args::<PairT<Object, Object>, Object, Object>(
            builtin::CreateObjectFromSlowBoilerplateHelper,
            TNode::from_t_node_context(context),
            current_allocation_site.value(),
            item,
        );
        clone.assign(self.projection::<0, Object, Object, Object>(clone_and_next_allocation_site));
        self.goto_if(
            TNode::from_t_node(self.is_undefined(
                clone.value(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_185_VALUE.p() }),
            )),
            bailout,
            GotoHint::None,
        );
        current_allocation_site.assign(self.projection::<1, Object, Object, Object>(clone_and_next_allocation_site));
        self.goto(cloned);
    }

    #[inline]
    pub unsafe fn clone_elements_of_fixed_array(
        &self,
        mut elements: TNode<FixedArrayBase>,
        length: TNode<Uint32T>,
        elements_kind: TNode<Int32T>,
        current_allocation_site: Ptr<TypedCodeAssemblerVariable<Object>>,
        mut context: TNode<Context>,
        done: Ptr<CodeAssemblerLabel>,
        mut bailout: Ptr<CodeAssemblerLabel>,
    ) {
        let loop_body = CloneElementsOfFixedArrayClosure {
            this_: self.p(),
            current_allocation_site,
            elements: elements.p(),
            context: context.p(),
            bailout: bailout.p(),
        };
        let loop_vars =
            CodeAssemblerVariableList::with_list(initializer_list::of(&[current_allocation_site.cast()]), self.zone());
        {
            let a = self.int_ptr_constant(0);
            let a_2 = self.signed_word_t(TNode::from_t_node_uint_ptr_t(
                self.change_uint32_to_word(TNode::from_t_node_uint32_t(length)),
            ));
            rt::object!(
                function<*const __policy_storage, *mut TNode<IntPtrT>>,
                t = function::<*const __policy_storage, *mut TNode<IntPtrT>>::construct::<
                    CloneElementsOfFixedArrayClosure,
                >(loop_body)
            );
            self.build_fast_loop_code_assembler_variable_list::<IntPtrT, { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 }>(loop_vars.p(), a, a_2, t, 1, CodeStubAssembler::LOOP_UNROLLING, IndexAdvanceMode::Post);
        }
        self.goto(done);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CloneElementsOfFixedArrayClosure {
    pub this_: Ptr<SlowBoilerplateCloneAssembler>,
    pub current_allocation_site: Ptr<TypedCodeAssemblerVariable<Object>>,
    pub elements: Ptr<TNode<FixedArrayBase>>,
    pub context: Ptr<TNode<Context>>,
    pub bailout: Ptr<Ptr<CodeAssemblerLabel>>,
}

#[cfg(feature = "builtins")]
impl CloneElementsOfFixedArrayClosure {
    #[inline]
    pub unsafe fn call(&self, index: TNode<IntPtrT>) {
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            clone = TypedCodeAssemblerVariable::<Object>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
                self.this_.base_code_assembler.p()
            )
        );
        rt::object!(
            cloned = CodeAssemblerLabel::construct_with_merged_variable(
                self.this_.base_code_assembler.p(),
                clone.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            done_with_element = CodeAssemblerLabel::construct_with_merged_variable(
                self.this_.base_code_assembler.p(),
                self.current_allocation_site.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let element = self.this_.load_fixed_array_element_t_node::<IntPtrT>(
            cast_2!(self, *self.elements, FixedArrayBase, FixedArray),
            index,
            0,
            CheckBounds::Always,
        );
        self.this_.clone_if_object_or_array(
            element,
            clone,
            self.current_allocation_site,
            *self.context,
            cloned,
            done_with_element,
            *self.bailout,
        );
        self.this_.bind(cloned);
        self.this_.store_fixed_array_element_t_node_object::<IntPtrT>(
            cast_2!(self, *self.elements, FixedArrayBase, FixedArray),
            index,
            clone.value(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            0,
            CheckBounds::Always,
        );
        self.this_.goto(done_with_element);
        self.this_.bind(done_with_element);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn CreateArrayFromSlowBoilerplate(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = CreateArrayFromSlowBoilerplateAssembler::construct(state));
        state.set_initial_debug_information(
            c"CreateArrayFromSlowBoilerplate".p(),
            c"../../src/builtins/builtins-array-gen.cc".p(),
            2237,
        );
        assembler.emit_builtin_prolog(builtin::CreateArrayFromSlowBoilerplate);
        assembler.generate_create_array_from_slow_boilerplate_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateArrayFromSlowBoilerplateAssembler {
    pub base: SlowBoilerplateCloneAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(CreateArrayFromSlowBoilerplateAssembler, base: SlowBoilerplateCloneAssembler);

#[cfg(feature = "builtins")]
impl CreateArrayFromSlowBoilerplateAssembler {
    pub unsafe fn generate_create_array_from_slow_boilerplate_impl(&self) {
        let context = self.parameter::<Context>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_6::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_36_VALUE.p() }),
        );
        let feedback_vector = self.parameter::<FeedbackVector>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_6::FeedbackVector,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_976_VALUE.p() }),
        );
        let slot = self.parameter::<TaggedIndex>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_6::Slot,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1135_VALUE.p() }),
        );
        rt::object!(
            call_runtime =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let maybe_allocation_site =
            cast!(self, self.load_feedback_vector_slot::<TaggedIndex>(feedback_vector, slot, 0), MaybeObject, Object);
        self.goto_if_not(TNode::from_t_node(self.has_boilerplate(maybe_allocation_site)), call_runtime, GotoHint::None);
        let allocation_site = cast!(self, maybe_allocation_site, Object, AllocationSite);
        let boilerplate = cast!(self, self.load_boilerplate(allocation_site), JSObject, JSArray);
        let clone_and_next_allocation_site = self
            .call_builtin_with_2_args::<PairT<Object, Object>, AllocationSite, JSArray>(
                builtin::CreateArrayFromSlowBoilerplateHelper,
                TNode::from_t_node_context(context),
                allocation_site,
                boilerplate,
            );
        let result = self.projection::<0, Object, Object, Object>(clone_and_next_allocation_site);
        self.goto_if(
            TNode::from_t_node(self.is_undefined(
                result,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_809_VALUE.p() }),
            )),
            call_runtime,
            GotoHint::None,
        );
        self.return_(result);
        self.bind(call_runtime);
        let boilerplate_descriptor = self.parameter::<ArrayBoilerplateDescription>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_6::BoilerplateDescriptor,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1521_VALUE.p() }),
        );
        let flags = self.parameter::<Smi>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_6::Flags,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_488_VALUE.p() }),
        );
        let result = self
            .call_runtime_with_4_args_2::<Object, FeedbackVector, TaggedIndex, ArrayBoilerplateDescription, Smi>(
                FunctionId::CreateArrayLiteral,
                TNode::from_t_node_context(context),
                feedback_vector,
                slot,
                boilerplate_descriptor,
                flags,
            );
        self.return_(result);
    }

    #[inline]
    pub unsafe fn destroy(&self) { SlowBoilerplateCloneAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        SlowBoilerplateCloneAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_6,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(self, index as i32, loc)
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for CreateArrayFromSlowBoilerplateAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateArrayFromSlowBoilerplateAssembler) {
        CreateArrayFromSlowBoilerplateAssembler::destroy(&*this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn CreateObjectFromSlowBoilerplate(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = CreateObjectFromSlowBoilerplateAssembler::construct(state));
        state.set_initial_debug_information(
            c"CreateObjectFromSlowBoilerplate".p(),
            c"../../src/builtins/builtins-array-gen.cc".p(),
            2273,
        );
        assembler.emit_builtin_prolog(builtin::CreateObjectFromSlowBoilerplate);
        assembler.generate_create_object_from_slow_boilerplate_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateObjectFromSlowBoilerplateAssembler {
    pub base: SlowBoilerplateCloneAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(CreateObjectFromSlowBoilerplateAssembler, base: SlowBoilerplateCloneAssembler);

#[cfg(feature = "builtins")]
impl CreateObjectFromSlowBoilerplateAssembler {
    pub unsafe fn generate_create_object_from_slow_boilerplate_impl(&self) {
        let context = self.parameter::<Context>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_7::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1742_VALUE.p() }),
        );
        let feedback_vector = self.parameter::<FeedbackVector>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_7::FeedbackVector,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1211_VALUE.p() }),
        );
        let slot = self.parameter::<TaggedIndex>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_7::Slot,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_215_VALUE.p() }),
        );
        rt::object!(
            call_runtime =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let maybe_allocation_site =
            cast!(self, self.load_feedback_vector_slot::<TaggedIndex>(feedback_vector, slot, 0), MaybeObject, Object);
        self.goto_if_not(TNode::from_t_node(self.has_boilerplate(maybe_allocation_site)), call_runtime, GotoHint::None);
        let allocation_site = cast!(self, maybe_allocation_site, Object, AllocationSite);
        let boilerplate = self.load_boilerplate(allocation_site);
        let clone_and_next_allocation_site = self
            .call_builtin_with_2_args::<PairT<Object, Object>, AllocationSite, JSObject>(
                builtin::CreateObjectFromSlowBoilerplateHelper,
                TNode::from_t_node_context(context),
                allocation_site,
                boilerplate,
            );
        let result = self.projection::<0, Object, Object, Object>(clone_and_next_allocation_site);
        self.goto_if(
            TNode::from_t_node(self.is_undefined(
                result,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_704_VALUE.p() }),
            )),
            call_runtime,
            GotoHint::None,
        );
        self.return_(result);
        self.bind(call_runtime);
        let boilerplate_descriptor = self.parameter::<ObjectBoilerplateDescription>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_7::BoilerplateDescriptor,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1306_VALUE.p() }),
        );
        let flags = self.parameter::<Smi>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_7::Flags,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_373_VALUE.p() }),
        );
        let result = self
            .call_runtime_with_4_args_2::<Object, FeedbackVector, TaggedIndex, ObjectBoilerplateDescription, Smi>(
                FunctionId::CreateObjectLiteral,
                TNode::from_t_node_context(context),
                feedback_vector,
                slot,
                boilerplate_descriptor,
                flags,
            );
        self.return_(result);
    }

    #[inline]
    pub unsafe fn destroy(&self) { SlowBoilerplateCloneAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        SlowBoilerplateCloneAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_7,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(self, index as i32, loc)
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for CreateObjectFromSlowBoilerplateAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateObjectFromSlowBoilerplateAssembler) {
        CreateObjectFromSlowBoilerplateAssembler::destroy(&*this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn CreateArrayFromSlowBoilerplateHelper(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = CreateArrayFromSlowBoilerplateHelperAssembler::construct(state));
        state.set_initial_debug_information(
            c"CreateArrayFromSlowBoilerplateHelper".p(),
            c"../../src/builtins/builtins-array-gen.cc".p(),
            2310,
        );
        assembler.emit_builtin_prolog(builtin::CreateArrayFromSlowBoilerplateHelper);
        assembler.generate_create_array_from_slow_boilerplate_helper_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateArrayFromSlowBoilerplateHelperAssembler {
    pub base: SlowBoilerplateCloneAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(CreateArrayFromSlowBoilerplateHelperAssembler, base: SlowBoilerplateCloneAssembler);

#[cfg(feature = "builtins")]
impl CreateArrayFromSlowBoilerplateHelperAssembler {
    pub unsafe fn generate_create_array_from_slow_boilerplate_helper_impl(&self) {
        let context = self.parameter::<Context>(
            CreateFromSlowBoilerplateHelperDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_538_VALUE.p() }),
        );
        let allocation_site = self.parameter::<AllocationSite>(
            CreateFromSlowBoilerplateHelperDescriptorParameterIndices::AllocationSite,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1669_VALUE.p() }),
        );
        let boilerplate = self.parameter::<JSArray>(
            CreateFromSlowBoilerplateHelperDescriptorParameterIndices::Boilerplate,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_803_VALUE.p() }),
        );
        self.perform_stack_check(context);
        let boilerplate_elements = self.load_elements(TNode::from_t_node_js_array(boilerplate));
        let length = self.load_fixed_array_base_length_as_uint32(boilerplate_elements);
        // If the array contains other arrays (either directly or inside objects),
        // the AllocationSite tree is stored as a list (AllocationSite::nested_site)
        // in pre-order. See AllocationSiteUsageContext.
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            current_allocation_site = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(self.base_code_assembler.p())
        );
        current_allocation_site.assign(TNode::<Object>::from_t_node_allocation_site(allocation_site));
        rt::object!(
            done = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                current_allocation_site.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            bailout = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                current_allocation_site.cast(),
                CodeAssemblerLabelType::Deferred
            )
        );
        // Keep in sync with ArrayLiteralBoilerplateBuilder::is_fast_cloning_supported.
        // TODO(42204675): Detect this in advance when constructing the boilerplate.
        self.goto_if(
            TNode::from_t_node(self.uint32_greater_than_or_equal(
                TNode::from_t_node_uint32_t(length),
                TNode::from_t_node_uint32_t(
                    self.uint32_constant(ConstructorBuiltins::MAXIMUM_CLONED_SHALLOW_ARRAY_ELEMENTS as u32),
                ),
            )),
            bailout,
            GotoHint::None,
        );
        // First clone the array as if was a simple, shallow array:
        let array = self.clone_fast_js_array(
            context,
            boilerplate,
            optional_3::from_value_2(allocation_site),
            HoleConversionMode::DontConvert,
        );
        // Then fix up each element by cloning it (if it's an object or an array).
        let elements = self.load_elements(TNode::from_t_node_js_array(array));
        // If the boilerplate array is COW, it won't contain objects or arrays.
        self.goto_if(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_map(self.load_map(TNode::from_t_node_fixed_array_base(elements))),
                TNode::from_t_node_map_read_only(self.fixed_cow_array_map_constant()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_322_VALUE.p() }),
            )),
            done,
            GotoHint::None,
        );
        // If the elements kind is not between PACKED_ELEMENTS and HOLEY_ELEMENTS, it
        // cannot contain objects or arrays.
        let elements_kind = self.load_elements_kind(TNode::from_t_node_js_array(boilerplate));
        self.goto_if(
            TNode::from_t_node(self.uint32_greater_than(
                TNode::from_t_node_uint32_t(self.unsigned(TNode::from_t_node_int32_t(
                    self.int32_sub(elements_kind, self.int32_constant(ElementsKind::PACKED_ELEMENTS as i32)),
                ))),
                TNode::from_t_node_uint32_t(self.uint32_constant(
                    (ElementsKind::HOLEY_ELEMENTS as u32).wrapping_sub(ElementsKind::PACKED_ELEMENTS as u32),
                )),
            )),
            done,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_uint32_t(length),
                TNode::from_t_node_uint32_t(self.uint32_constant(0)),
            )),
            done,
            GotoHint::None,
        );
        self.clone_elements_of_fixed_array(
            elements,
            length,
            elements_kind,
            current_allocation_site,
            context,
            done,
            bailout,
        );
        self.bind(done);
        self.return_with_value2(TNode::from_t_node_js_array(array), current_allocation_site.value());
        self.bind(bailout);
        self.return_with_value2(
            TNode::from_t_node_undefined_read_only(self.undefined_constant()),
            TNode::from_t_node_undefined_read_only(self.undefined_constant()),
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { SlowBoilerplateCloneAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        SlowBoilerplateCloneAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: CreateFromSlowBoilerplateHelperDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for CreateArrayFromSlowBoilerplateHelperAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateArrayFromSlowBoilerplateHelperAssembler) {
        CreateArrayFromSlowBoilerplateHelperAssembler::destroy(&*this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn CreateObjectFromSlowBoilerplateHelper(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = CreateObjectFromSlowBoilerplateHelperAssembler::construct(state));
        state.set_initial_debug_information(
            c"CreateObjectFromSlowBoilerplateHelper".p(),
            c"../../src/builtins/builtins-array-gen.cc".p(),
            2371,
        );
        assembler.emit_builtin_prolog(builtin::CreateObjectFromSlowBoilerplateHelper);
        assembler.generate_create_object_from_slow_boilerplate_helper_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateObjectFromSlowBoilerplateHelperAssembler {
    pub base: SlowBoilerplateCloneAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(CreateObjectFromSlowBoilerplateHelperAssembler, base: SlowBoilerplateCloneAssembler);

#[cfg(feature = "builtins")]
impl CreateObjectFromSlowBoilerplateHelperAssembler {
    pub unsafe fn generate_create_object_from_slow_boilerplate_helper_impl(&self) {
        let mut context = self.parameter::<Context>(
            CreateFromSlowBoilerplateHelperDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_924_VALUE.p() }),
        );
        let allocation_site = self.parameter::<AllocationSite>(
            CreateFromSlowBoilerplateHelperDescriptorParameterIndices::AllocationSite,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_423_VALUE.p() }),
        );
        let boilerplate = self.parameter::<JSObject>(
            CreateFromSlowBoilerplateHelperDescriptorParameterIndices::Boilerplate,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1161_VALUE.p() }),
        );
        self.perform_stack_check(context);
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            current_allocation_site = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(self.base_code_assembler.p())
        );
        current_allocation_site.assign(TNode::<Object>::from_t_node_allocation_site(allocation_site));
        rt::object!(
            bailout = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                current_allocation_site.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        // Keep in sync with ObjectLiteralBoilerplateBuilder::is_fast_cloning_supported.
        // The property count needs to be below
        // ConstructorBuiltins::MAXIMUM_CLONED_SHALLOW_OBJECT_PROPERTIES.
        // CreateShallowObjectLiteral already bails out if all properties don't fit
        // in-object, so we don't need to check the property count here.
        // TODO(42204675): Detect this in advance when constructing the boilerplate.
        let elements_kind = self.load_elements_kind(TNode::from_t_node_js_object(boilerplate));
        self.goto_if(
            TNode::from_t_node(self.int32_greater_than(
                TNode::from_t_node_int32_t(elements_kind),
                TNode::from_t_node_int32_t(self.int32_constant(ElementsKind::LAST_FAST_ELEMENTS_KIND as i32)),
            )),
            bailout,
            GotoHint::None,
        );
        let bailout_if_dictionary_properties_true = true;
        rt::object!(constructor_assembler = ConstructorBuiltinsAssembler::construct(self.state()));
        let mut object = cast!(
            self,
            constructor_assembler.create_shallow_object_literal_js_object(
                boilerplate,
                bailout,
                bailout_if_dictionary_properties_true
            ),
            HeapObject,
            JSObject
        );
        // Fix up the object properties and elements and consume the correct amount of
        // AllocationSites. To iterate the AllocationSites in the correct order, we
        // need to first iterate the in-object properties and then the elements.

        // Assert that there aren't any out of object properties (if there are, we
        // must have bailed out already):
        // In-object properties:
        {
            let loop_body = GenerateCreateObjectFromSlowBoilerplateHelperImplClosure {
                this_: self.p(),
                current_allocation_site,
                object: object.p(),
                context: context.p(),
                bailout,
            };
            let boilerplate_map = self.load_map(TNode::from_t_node_js_object(boilerplate));
            let instance_size = self.times_tagged_size(self.load_map_instance_size_in_words(boilerplate_map));
            let loop_vars = CodeAssemblerVariableList::with_list(
                initializer_list::of(&[current_allocation_site.cast()]),
                self.zone(),
            );
            let a = self.int_ptr_constant(JSObject::HEADER_SIZE as isize);
            rt::object!(
                function<*const __policy_storage, *mut TNode<IntPtrT>>,
                t = function::<*const __policy_storage, *mut TNode<IntPtrT>>::construct::<
                    GenerateCreateObjectFromSlowBoilerplateHelperImplClosure,
                >(loop_body)
            );
            self.build_fast_loop_code_assembler_variable_list::<IntPtrT, { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 }>(loop_vars.p(), a, instance_size, t, TAGGED_SIZE, CodeStubAssembler::LOOP_UNROLLING, IndexAdvanceMode::Post);
        }
        // Elements:
        {
            rt::object!(
                done_with_elements =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            let elements = self.load_elements(object);
            self.goto_if(
                TNode::from_t_node(self.is_empty_fixed_array(
                    TNode::from_t_node_fixed_array_base(elements),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1889_VALUE.p() }),
                )),
                done_with_elements,
                GotoHint::None,
            );
            // Object elements are never COW and never SMI_ELEMENTS etc.
            self.clone_elements_of_fixed_array(
                elements,
                self.load_fixed_array_base_length_as_uint32(elements),
                self.load_elements_kind(TNode::from_t_node_js_object(object)),
                current_allocation_site,
                context,
                done_with_elements,
                bailout,
            );
            self.bind(done_with_elements);
        }
        self.return_with_value2(TNode::from_t_node_js_object(object), current_allocation_site.value());
        self.bind(bailout);
        // We can't solve this case by calling into runtime_create_object_literal,
        // since it's currently not suitable for creating a nested objects (e.g.,
        // doesn't return the next AllocationSite).
        self.return_with_value2(
            TNode::from_t_node_undefined_read_only(self.undefined_constant()),
            TNode::from_t_node_undefined_read_only(self.undefined_constant()),
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { SlowBoilerplateCloneAssembler::destroy(self); }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateCreateObjectFromSlowBoilerplateHelperImplClosure {
    pub this_: Ptr<CreateObjectFromSlowBoilerplateHelperAssembler>,
    pub current_allocation_site: Ptr<TypedCodeAssemblerVariable<Object>>,
    pub object: Ptr<TNode<JSObject>>,
    pub context: Ptr<TNode<Context>>,
    pub bailout: Ptr<CodeAssemblerLabel>,
}

#[cfg(feature = "builtins")]
impl GenerateCreateObjectFromSlowBoilerplateHelperImplClosure {
    #[inline]
    pub unsafe fn call(&self, offset: TNode<IntPtrT>) {
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            clone = TypedCodeAssemblerVariable::<Object>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
                self.this_.base_code_assembler.p()
            )
        );
        rt::object!(
            cloned = CodeAssemblerLabel::construct_with_merged_variable(
                self.this_.base_code_assembler.p(),
                clone.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            done_with_field = CodeAssemblerLabel::construct_with_merged_variable(
                self.this_.base_code_assembler.p(),
                self.current_allocation_site.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let field = self.this_.load_object_field_int_ptr_t(TNode::from_t_node_js_object(*self.object), offset);
        self.this_.clone_if_object_or_array(
            field,
            clone,
            self.current_allocation_site,
            *self.context,
            cloned,
            done_with_field,
            self.bailout,
        );
        self.this_.bind(cloned);
        self.this_.store_object_field_int_ptr_t_object(
            TNode::from_t_node_js_object(*self.object),
            offset,
            clone.value(),
        );
        self.this_.goto(done_with_field);
        self.this_.bind(done_with_field);
    }
}

#[cfg(feature = "builtins")]
impl CreateObjectFromSlowBoilerplateHelperAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        SlowBoilerplateCloneAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: CreateFromSlowBoilerplateHelperDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for CreateObjectFromSlowBoilerplateHelperAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateObjectFromSlowBoilerplateHelperAssembler) {
        CreateObjectFromSlowBoilerplateHelperAssembler::destroy(&*this)
    }
}
