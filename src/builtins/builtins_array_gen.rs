// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-array-gen.cc, src/builtins/builtins-array-gen.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::codegen::tnode::TNode;
use crate::src::compiler::code_assembler::CodeAssembler;
use crate::src::objects::contexts::ContextField;
#[cfg(feature = "builtins")]
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
#[cfg(feature = "builtins")]
use crate::lib::functional::function_26;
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
    SOURCE_LOCATION_IMPL_1023_VALUE, SOURCE_LOCATION_IMPL_1027_VALUE, SOURCE_LOCATION_IMPL_1035_VALUE,
    SOURCE_LOCATION_IMPL_1062_VALUE, SOURCE_LOCATION_IMPL_1068_VALUE, SOURCE_LOCATION_IMPL_107_VALUE,
    SOURCE_LOCATION_IMPL_1101_VALUE, SOURCE_LOCATION_IMPL_1116_VALUE, SOURCE_LOCATION_IMPL_1136_VALUE,
    SOURCE_LOCATION_IMPL_11_VALUE, SOURCE_LOCATION_IMPL_1200_VALUE, SOURCE_LOCATION_IMPL_1223_VALUE,
    SOURCE_LOCATION_IMPL_1225_VALUE, SOURCE_LOCATION_IMPL_1229_VALUE, SOURCE_LOCATION_IMPL_1250_VALUE,
    SOURCE_LOCATION_IMPL_1289_VALUE, SOURCE_LOCATION_IMPL_1294_VALUE, SOURCE_LOCATION_IMPL_1337_VALUE,
    SOURCE_LOCATION_IMPL_1338_VALUE, SOURCE_LOCATION_IMPL_1353_VALUE, SOURCE_LOCATION_IMPL_1359_VALUE,
    SOURCE_LOCATION_IMPL_136_VALUE, SOURCE_LOCATION_IMPL_1386_VALUE, SOURCE_LOCATION_IMPL_1396_VALUE,
    SOURCE_LOCATION_IMPL_1438_VALUE, SOURCE_LOCATION_IMPL_1498_VALUE, SOURCE_LOCATION_IMPL_1517_VALUE,
    SOURCE_LOCATION_IMPL_1539_VALUE, SOURCE_LOCATION_IMPL_1593_VALUE, SOURCE_LOCATION_IMPL_1606_VALUE,
    SOURCE_LOCATION_IMPL_1619_VALUE, SOURCE_LOCATION_IMPL_1622_VALUE, SOURCE_LOCATION_IMPL_1670_VALUE,
    SOURCE_LOCATION_IMPL_1676_VALUE, SOURCE_LOCATION_IMPL_1690_VALUE, SOURCE_LOCATION_IMPL_1693_VALUE,
    SOURCE_LOCATION_IMPL_1706_VALUE, SOURCE_LOCATION_IMPL_1735_VALUE, SOURCE_LOCATION_IMPL_1743_VALUE,
    SOURCE_LOCATION_IMPL_1747_VALUE, SOURCE_LOCATION_IMPL_1761_VALUE, SOURCE_LOCATION_IMPL_1763_VALUE,
    SOURCE_LOCATION_IMPL_1769_VALUE, SOURCE_LOCATION_IMPL_1775_VALUE, SOURCE_LOCATION_IMPL_1781_VALUE,
    SOURCE_LOCATION_IMPL_1783_VALUE, SOURCE_LOCATION_IMPL_1786_VALUE, SOURCE_LOCATION_IMPL_1796_VALUE,
    SOURCE_LOCATION_IMPL_181_VALUE, SOURCE_LOCATION_IMPL_182_VALUE, SOURCE_LOCATION_IMPL_1834_VALUE,
    SOURCE_LOCATION_IMPL_1849_VALUE, SOURCE_LOCATION_IMPL_1852_VALUE, SOURCE_LOCATION_IMPL_1859_VALUE,
    SOURCE_LOCATION_IMPL_1911_VALUE, SOURCE_LOCATION_IMPL_1920_VALUE, SOURCE_LOCATION_IMPL_1952_VALUE,
    SOURCE_LOCATION_IMPL_19_VALUE, SOURCE_LOCATION_IMPL_2009_VALUE, SOURCE_LOCATION_IMPL_221_VALUE,
    SOURCE_LOCATION_IMPL_239_VALUE, SOURCE_LOCATION_IMPL_255_VALUE, SOURCE_LOCATION_IMPL_293_VALUE,
    SOURCE_LOCATION_IMPL_339_VALUE, SOURCE_LOCATION_IMPL_356_VALUE, SOURCE_LOCATION_IMPL_399_VALUE,
    SOURCE_LOCATION_IMPL_404_VALUE, SOURCE_LOCATION_IMPL_439_VALUE, SOURCE_LOCATION_IMPL_464_VALUE,
    SOURCE_LOCATION_IMPL_466_VALUE, SOURCE_LOCATION_IMPL_483_VALUE, SOURCE_LOCATION_IMPL_507_VALUE,
    SOURCE_LOCATION_IMPL_513_VALUE, SOURCE_LOCATION_IMPL_534_VALUE, SOURCE_LOCATION_IMPL_538_VALUE,
    SOURCE_LOCATION_IMPL_545_VALUE, SOURCE_LOCATION_IMPL_562_VALUE, SOURCE_LOCATION_IMPL_594_VALUE,
    SOURCE_LOCATION_IMPL_60_VALUE, SOURCE_LOCATION_IMPL_618_VALUE, SOURCE_LOCATION_IMPL_622_VALUE,
    SOURCE_LOCATION_IMPL_645_VALUE, SOURCE_LOCATION_IMPL_669_VALUE, SOURCE_LOCATION_IMPL_673_VALUE,
    SOURCE_LOCATION_IMPL_686_VALUE, SOURCE_LOCATION_IMPL_692_VALUE, SOURCE_LOCATION_IMPL_716_VALUE,
    SOURCE_LOCATION_IMPL_722_VALUE, SOURCE_LOCATION_IMPL_729_VALUE, SOURCE_LOCATION_IMPL_734_VALUE,
    SOURCE_LOCATION_IMPL_741_VALUE, SOURCE_LOCATION_IMPL_743_VALUE, SOURCE_LOCATION_IMPL_762_VALUE,
    SOURCE_LOCATION_IMPL_790_VALUE, SOURCE_LOCATION_IMPL_803_VALUE, SOURCE_LOCATION_IMPL_815_VALUE,
    SOURCE_LOCATION_IMPL_839_VALUE, SOURCE_LOCATION_IMPL_83_VALUE, SOURCE_LOCATION_IMPL_844_VALUE,
    SOURCE_LOCATION_IMPL_858_VALUE, SOURCE_LOCATION_IMPL_870_VALUE, SOURCE_LOCATION_IMPL_873_VALUE,
    SOURCE_LOCATION_IMPL_879_VALUE, SOURCE_LOCATION_IMPL_88_VALUE, SOURCE_LOCATION_IMPL_890_VALUE,
    SOURCE_LOCATION_IMPL_918_VALUE, SOURCE_LOCATION_IMPL_984_VALUE, SOURCE_LOCATION_IMPL_991_VALUE,
    SOURCE_LOCATION_IMPL_992_VALUE, SOURCE_LOCATION_IMPL_995_VALUE,
};
#[cfg(feature = "builtins")]
use crate::src::builtins::copies::src::codegen::tnode::{
    PHI_MACHINE_REPRESENTATION_OF_FLOAT64_T, PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T,
};
#[cfg(feature = "builtins")]
use crate::src::codegen::code_stub_assembler::{CodeStubArguments, CodeStubAssembler};
#[cfg(feature = "builtins")]
use crate::src::codegen::define_code_stub_assembler_macros::{bind, bind_2, bind_4};
#[cfg(feature = "builtins")]
use crate::src::codegen::interface_descriptors::{
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_11, ArrayIncludesHoleyDoublesDescriptorParameterIndices_12,
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_13, ArrayIncludesHoleyDoublesDescriptorParameterIndices_14,
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_18, ArrayIncludesHoleyDoublesDescriptorParameterIndices_2,
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_3, ArrayIncludesHoleyDoublesDescriptorParameterIndices_4,
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_5, ArrayIncludesHoleyDoublesDescriptorParameterIndices_54,
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_55,
};
#[cfg(not(feature = "libv8.so"))]
use crate::instance_types;
#[cfg(not(feature = "libv8.so"))]
use crate::builtin_definitions::builtin;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::functional::{__policy_storage, function};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::initializer_list::initializer_list;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::list::{__list_iterator, list, ne};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::allocator;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::optional::{NULLOPT, optional};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::source_location::source_location;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::type_traits::{CallWithArgs, CallWithRet};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::utility::{make_pair, swap_mut};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::vector::vector;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BitField};
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::flags::Flags;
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
use crate::src::codegen::machine_type::MachineType;
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::tnode::{
    BoolT, Float64T, Int32T, IntPtrT, IntegralT, MachineRepresentationOf, PHI_MACHINE_REPRESENTATION_OF,
    PHI_MACHINE_REPRESENTATION_OF_BOOLEAN, PHI_MACHINE_REPRESENTATION_OF_JS_ANY, PHI_MACHINE_REPRESENTATION_OF_NUMBER,
    PHI_MACHINE_REPRESENTATION_OF_OBJECT, PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T, PairT, Uint32T, UintPtrT, Word32T,
    WordT,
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
    CheckBounds, CodeAssemblerCheckedNode, CodeAssemblerLabel, CodeAssemblerLabelType, CodeAssemblerState,
    CodeAssemblerVariable, TypedCodeAssemblerVariable, cast, cast_2, cast_3,
};
#[cfg(not(feature = "libv8.so"))]
use crate::src::handles::handles::Handle;
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::factory::Factory;
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::factory_base::FactoryBase;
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
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSArrayBufferView, JSTypedArray};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::js_function::JSFunction;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::js_objects::{JSObject, JSReceiver};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::literal_objects::{ArrayBoilerplateDescription, ObjectBoilerplateDescription};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::map::Map;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::name::Name;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::objects::{Object, WriteBarrierMode};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::oddball::{Boolean, Oddball};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::smi::Smi;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::string::{InternalizedString, String};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::tagged_index::TaggedIndex;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::union::{JSAny, JSAnyNotSmi, MaybeObject, Number, UnionHeapObject};
#[cfg(not(feature = "libv8.so"))]
use crate::src::runtime::runtime::FunctionId;
#[cfg(not(feature = "libv8.so"))]
use crate::src::zone::zone_containers::CodeAssemblerVariableList;
#[cfg(not(feature = "libv8.so"))]
use rt::offset_of;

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
    pub name: *const i8,
    pub k: TypedCodeAssemblerVariable<UintPtrT>,
    pub a: TypedCodeAssemblerVariable<JSAny>,
    pub fully_spec_compliant: CodeAssemblerLabel,
    pub source_elements_kind: ElementsKind,
}

#[cfg(feature = "builtins")]
impl ArrayBuiltinsAssembler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CodeAssemblerLabel::destroy(&raw mut (*this).fully_spec_compliant);
        TypedCodeAssemblerVariable::<JSAny>::destroy(&raw mut (*this).a);
        TypedCodeAssemblerVariable::<UintPtrT>::destroy(&raw mut (*this).k);
        CodeStubAssembler::destroy(this as *mut CodeStubAssembler);
    }

    pub unsafe fn typed_array_map_processor_plain(p0: *mut Self, p1: usize, p2: usize) -> TNode<JSAny> {
        Self::typed_array_map_processor(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    #[inline]
    pub unsafe fn call_js_array_array_join_concat_to_sequential_string(
        this: *mut Self,
        fixed_array: TNode<FixedArray>,
        length: TNode<IntPtrT>,
        sep: TNode<String>,
        dest: TNode<String>,
    ) -> TNode<String> {
        let func = CodeAssembler::external_constant(
            this as *mut CodeAssembler,
            ExternalReference::jsarray_array_join_concat_to_sequential_string(),
        );
        let isolate_ptr =
            CodeAssembler::external_constant(this as *mut CodeAssembler, ExternalReference::isolate_address());
        CodeAssembler::unchecked_cast::<String>(
            this as *mut CodeAssembler,
            CodeAssembler::call_c_function_machine_type_pair_node::<
                ExternalReference,
                FixedArray,
                IntPtrT,
                String,
                String,
            >(
                this as *mut CodeAssembler,
                func.to_node_ptr(),
                optional::<MachineType>::from_v(/* <return> String */ MachineType::AnyTagged()),
                make_pair::<MachineType, TNode<ExternalReference>>(MachineType::Pointer(), isolate_ptr),
                make_pair::<MachineType, TNode<FixedArray>>(MachineType::AnyTagged(), fixed_array),
                make_pair::<MachineType, TNode<IntPtrT>>(MachineType::IntPtr(), length),
                make_pair::<MachineType, TNode<String>>(MachineType::AnyTagged(), sep),
                make_pair::<MachineType, TNode<String>>(MachineType::AnyTagged(), dest),
            ),
        )
    }

    #[inline]
    pub unsafe fn context(this: *mut Self) -> TNode<Context> { (*this).context }

    #[inline]
    pub unsafe fn argc(this: *mut Self) -> TNode<IntPtrT> { (*this).argc }

    #[inline]
    pub unsafe fn o(this: *mut Self) -> TNode<JSReceiver> { (*this).o }

    #[inline]
    pub unsafe fn len(this: *mut Self) -> TNode<UintPtrT> { (*this).len }

    #[inline]
    pub unsafe fn callbackfn(this: *mut Self) -> TNode<Object> { (*this).callbackfn }

    #[inline]
    pub unsafe fn this_arg(this: *mut Self) -> TNode<JSAny> { (*this).this_arg }

    #[inline]
    pub unsafe fn a(this: *mut Self) -> TNode<JSAny> {
        TypedCodeAssemblerVariable::<JSAny>::value(&raw const (*this).a)
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArrayBuiltinsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayBuiltinsAssembler) { ArrayBuiltinsAssembler::destroy(this) }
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
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
        (*this).callbackfn = TNode::<Object>::new();
        (*this).o = TNode::<JSReceiver>::new();
        (*this).this_arg = TNode::<JSAny>::new();
        (*this).len = TNode::<UintPtrT>::new();
        (*this).context = TNode::<Context>::new();
        (*this).receiver = TNode::<JSAny>::new();
        (*this).argc = TNode::<IntPtrT>::new();
        (*this).fast_typed_array_target = TNode::<BoolT>::new();
        (*this).name = std::ptr::null::<i8>();
        TypedCodeAssemblerVariable::<UintPtrT>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 }>(
            &raw mut (*this).k,
            this as *mut CodeAssembler,
        );
        TypedCodeAssemblerVariable::<JSAny>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_JS_ANY as u8 }>(
            &raw mut (*this).a,
            this as *mut CodeAssembler,
        );
        CodeAssemblerLabel::construct_with_vars(
            &raw mut (*this).fully_spec_compliant,
            this as *mut CodeAssembler,
            initializer_list::of(&[
                &raw mut (*this).k as *mut CodeAssemblerVariable,
                &raw mut (*this).a as *mut CodeAssemblerVariable,
            ]),
            CodeAssemblerLabelType::NonDeferred,
        );
        (*this).source_elements_kind = ElementsKind::NO_ELEMENTS;
    }

    pub unsafe fn typed_array_map_result_generator(this: *mut Self) {
        // 6. Let A be ? TypedArraySpeciesCreate(O, len).
        let original_array =
            <CodeAssemblerCheckedNode<JSReceiver, true>>::to_js_typed_array_t_node(&mut CodeAssembler::cast_t_node::<
                JSReceiver,
            >(
                this as *mut CodeAssembler,
                Self::o(this),
                rt::EMPTY.as_ptr(),
            ));
        let method_name: *const i8 = c"%TypedArray%.prototype.map".as_ptr();
        let a = TorqueGeneratedExportedMacrosAssembler::TypedArraySpeciesCreateByLength(
            &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
            Self::context(this),
            method_name,
            original_array,
            Self::len(this),
            TypedArrayAccessMode::Write,
        );
        // TODO(v8:11111): Make storing fast when the elements kinds only differ
        // because of their RAB/GSABness.
        (*this).fast_typed_array_target = CodeAssembler::word32_equal_word32_t(
            this as *mut CodeAssembler,
            TNode::<Word32T>::from_t_node_int32_t(CodeStubAssembler::load_elements_kind(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_js_typed_array(original_array),
            )),
            TNode::<Word32T>::from_t_node_int32_t(CodeStubAssembler::load_elements_kind(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_js_typed_array(a),
            )),
        );
        TypedCodeAssemblerVariable::<JSAny>::assign(&raw mut (*this).a, TNode::<JSAny>::from_t_node_js_typed_array(a));
    }

    /// See https://tc39.es/ecma262/#sec-%typedarray%.prototype.map.
    pub unsafe fn typed_array_map_processor(
        this: *mut Self,
        k_value: TNode<Object>,
        k: TNode<UintPtrT>,
    ) -> TNode<JSAny> {
        // 7c. Let mapped_value be ? Call(callbackfn, T, « kValue, k, O »).
        let k_number = CodeStubAssembler::change_uint_ptr_to_tagged(this as *mut CodeStubAssembler, k);
        let mapped_value = CodeStubAssembler::call_js_any_context::<Object, Object, Number, JSReceiver>(
            this as *mut CodeStubAssembler,
            Self::context(this),
            Self::callbackfn(this),
            Self::this_arg(this),
            k_value,
            k_number,
            Self::o(this),
        );
        rt::object!(
            fast = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            slow = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            done = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            bailout = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::Deferred)
        );
        // 7d. Perform ? Set(A, Pk, mapped_value, true).
        // Since we know that A is a TypedArray, this always ends up in
        // https://tc39.es/ecma262/#sec-integer-indexed-exotic-objects-set-p-v-receiver
        // and then https://tc39.es/ecma262/#sec-integerindexedelementset .
        CodeAssembler::branch_integral_t(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node((*this).fast_typed_array_target),
            fast,
            slow,
            BranchHint::None,
        );
        bind!(this, fast);
        // https://tc39.es/ecma262/#sec-integerindexedelementset
        // 2. If arrayTypeName is "BigUint64Array" or "BigInt64Array", let
        // numValue be ? ToBigInt(v).
        // 3. Otherwise, let numValue be ? ToNumber(value).
        let num_value: TNode<Object> = if is_bigint_typed_array_elements_kind((*this).source_elements_kind) {
            TNode::<Object>::from_t_node_bigint(CodeStubAssembler::to_bigint(
                this as *mut CodeStubAssembler,
                Self::context(this),
                TNode::<Object>::from_t_node_js_any(mapped_value),
            ))
        } else {
            TNode::<Object>::from_t_node_number(CodeStubAssembler::to_number_inline(
                this as *mut CodeStubAssembler,
                Self::context(this),
                TNode::<Object>::from_t_node_js_any(mapped_value),
            ))
        };
        // TODO(v8:4153): Consider checking IsDetachedBuffer() and calling
        // TypedArrayBuiltinsAssembler::store_js_typed_array_element_from_numeric() here
        // instead to avoid converting k_number back to UintPtrT.

        // Using source_elements_kind (not "target elements kind") is correct here,
        // because the fast branch is taken only when the source and the target
        // elements kinds match.

        // This can bailout if ValidateArray with kWrite fails (i.e., on a detached,
        // out of bounds, or immutable buffer).
        CodeStubAssembler::emit_element_store(
            this as *mut CodeStubAssembler,
            <CodeAssemblerCheckedNode<JSAny, true>>::to_js_object_t_node(&mut CodeAssembler::cast_t_node::<JSAny>(
                this as *mut CodeAssembler,
                Self::a(this),
                rt::EMPTY.as_ptr(),
            )),
            TNode::<Object>::from_t_node_number(k_number),
            num_value,
            (*this).source_elements_kind,
            KeyedAccessStoreMode::InBounds,
            bailout,
            Self::context(this),
            std::ptr::null_mut::<TypedCodeAssemblerVariable<Object>>(),
        );
        CodeAssembler::goto(this as *mut CodeAssembler, done);
        bind!(this, slow);
        CodeStubAssembler::set_property_strict(
            this as *mut CodeStubAssembler,
            Self::context(this),
            Self::a(this),
            TNode::<Object>::from_t_node_number(k_number),
            TNode::<Object>::from_t_node_js_any(mapped_value),
        );
        CodeAssembler::goto(this as *mut CodeAssembler, done);
        bind!(this, bailout);
        CodeStubAssembler::throw_type_error(
            this as *mut CodeStubAssembler,
            (*this).context,
            MessageTemplate::TypedArrayValidateWriteErrorOperation,
            (*this).name,
            std::ptr::null::<i8>(),
        );
        bind!(this, done);
        Self::a(this)
    }

    pub unsafe fn return_from_builtin(this: *mut Self, value: TNode<Object>) {
        if (*this).argc.to_node_ptr().is_null() {
            CodeAssembler::return_(this as *mut CodeAssembler, value);
        } else {
            rt::local!(args = CodeStubArguments::construct(this as *mut CodeStubAssembler, Self::argc(this)));
            CodeAssembler::pop_and_return(
                this as *mut CodeAssembler,
                CodeStubArguments::get_length_with_receiver(args).to_node_ptr(),
                value.to_node_ptr(),
            );
        }
    }

    pub unsafe fn init_iterating_array_builtin_body(
        this: *mut Self,
        context: TNode<Context>,
        receiver: TNode<JSAny>,
        callbackfn: TNode<Object>,
        this_arg: TNode<JSAny>,
        argc: TNode<IntPtrT>,
    ) {
        (*this).context = context;
        (*this).receiver = receiver;
        (*this).callbackfn = callbackfn;
        (*this).this_arg = this_arg;
        (*this).argc = argc;
    }

    pub unsafe fn generate_iterating_typed_array_builtin_body(
        this: *mut Self,
        name: *const i8,
        generator: *const function<*const __policy_storage, *mut Self>,
        processor: *const function_26,
        direction: ForEachDirection,
    ) {
        (*this).name = name;
        // ValidateTypedArray: https://tc39.es/ecma262/#sec-validatetypedarray

        rt::object!(
            throw_not_typed_array =
                CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::Deferred)
        );
        CodeAssembler::goto_if(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                this as *mut CodeStubAssembler,
                TNode::<MaybeObject>::from_t_node_js_any((*this).receiver),
            )),
            throw_not_typed_array,
            GotoHint::None,
        );
        let typed_array_map = CodeStubAssembler::load_map(
            this as *mut CodeStubAssembler,
            <CodeAssemblerCheckedNode<JSAny, true>>::to_heap_object_t_node(&mut CodeAssembler::cast_t_node::<JSAny>(
                this as *mut CodeAssembler,
                (*this).receiver,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::goto_if_not(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_js_typed_array_map(
                this as *mut CodeStubAssembler,
                typed_array_map,
            )),
            throw_not_typed_array,
            GotoHint::None,
        );
        let typed_array = <CodeAssemblerCheckedNode<JSAny, true>>::to_js_typed_array_t_node(
            &mut CodeAssembler::cast_t_node::<JSAny>(this as *mut CodeAssembler, (*this).receiver, rt::EMPTY.as_ptr()),
        );
        (*this).o = TNode::<JSReceiver>::from_t_node_js_typed_array(typed_array);
        rt::object!(
            throw_detached =
                CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::Deferred)
        );
        (*this).len = CodeStubAssembler::load_js_typed_array_length_and_validate(
            this as *mut CodeStubAssembler,
            typed_array,
            TypedArrayAccessMode::Read,
            throw_detached,
            optional::<TNode<Int32T>>::from_nullopt_t(NULLOPT),
        );
        rt::object!(
            throw_not_callable =
                CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            distinguish_types =
                CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        CodeAssembler::goto_if(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                this as *mut CodeStubAssembler,
                TNode::<MaybeObject>::from_t_node_object((*this).callbackfn),
            )),
            throw_not_callable,
            GotoHint::None,
        );
        CodeAssembler::branch_integral_t(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_callable_map(
                this as *mut CodeStubAssembler,
                CodeStubAssembler::load_map(this as *mut CodeStubAssembler, cast!(this, (*this).callbackfn)),
            )),
            distinguish_types,
            throw_not_callable,
            BranchHint::None,
        );
        bind!(this, throw_not_typed_array);
        CodeStubAssembler::throw_type_error(
            this as *mut CodeStubAssembler,
            (*this).context,
            MessageTemplate::NotTypedArray,
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
        );
        bind!(this, throw_not_callable);
        CodeStubAssembler::throw_type_error_object(
            this as *mut CodeStubAssembler,
            (*this).context,
            MessageTemplate::CalledNonCallable,
            optional::<TNode<Object>>::from_v_ref((*this).callbackfn),
            optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
            optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
        );
        bind!(this, throw_detached);
        CodeStubAssembler::throw_type_error(
            this as *mut CodeStubAssembler,
            (*this).context,
            MessageTemplate::TypedArrayValidateErrorOperation,
            (*this).name,
            std::ptr::null::<i8>(),
        );
        rt::object!(
            unexpected_instance_type =
                CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        bind!(this, unexpected_instance_type);
        CodeAssembler::unreachable(this as *mut CodeAssembler);
        rt::scoped!(vector<i32, allocator<i32>>, elements_kinds = vector::<i32, allocator<i32>>::from_initializer_list(initializer_list::of(&[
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
        while i < vector::<i32, allocator<i32>>::size(&raw const elements_kinds) {
            list::<CodeAssemblerLabel, allocator<CodeAssemblerLabel>>::emplace_back_array_builtins_assembler(
                labels,
                &mut { this },
            );
            i += 1;
        }
        rt::scoped!(
            vector<*mut CodeAssemblerLabel, allocator<*mut CodeAssemblerLabel>>,
            label_ptrs = vector::<*mut CodeAssemblerLabel, allocator<*mut CodeAssemblerLabel>>::new()
        );
        let mut begin = list::<CodeAssemblerLabel, allocator<CodeAssemblerLabel>>::begin_mut(labels);
        let end = list::<CodeAssemblerLabel, allocator<CodeAssemblerLabel>>::end_mut(labels);
        while ne::<CodeAssemblerLabel>(begin, end) {
            let label = begin.deref();
            vector::<*mut CodeAssemblerLabel, allocator<*mut CodeAssemblerLabel>>::push_back_move(
                &raw mut label_ptrs,
                label,
            );
            __list_iterator::<CodeAssemblerLabel>::inc(&raw mut begin);
        }
        bind!(this, distinguish_types);
        function::<*const __policy_storage, *mut Self>::call_2(generator, this);
        let array_buffer = CodeStubAssembler::load_js_array_buffer_view_buffer(
            this as *mut CodeStubAssembler,
            TNode::<JSArrayBufferView>::from_t_node_js_typed_array(typed_array),
        );
        let elements_kind = CodeStubAssembler::load_map_elements_kind(this as *mut CodeStubAssembler, typed_array_map);
        CodeAssembler::switch_i32(
            this as *mut CodeAssembler,
            elements_kind.to_node_ptr(),
            unexpected_instance_type,
            vector::<i32, allocator<i32>>::data_mut(&raw mut elements_kinds),
            vector::<*mut CodeAssemblerLabel, allocator<*mut CodeAssemblerLabel>>::data_mut(&raw mut label_ptrs),
            list::<CodeAssemblerLabel, allocator<CodeAssemblerLabel>>::size(labels),
        );
        let mut i: usize = 0;
        let mut it = list::<CodeAssemblerLabel, allocator<CodeAssemblerLabel>>::begin_mut(labels);
        while ne::<CodeAssemblerLabel>(it, list::<CodeAssemblerLabel, allocator<CodeAssemblerLabel>>::end_mut(labels)) {
            bind!(this, it.deref());
            (*this).source_elements_kind =
                ElementsKind::from_raw(*vector::<i32, allocator<i32>>::index_mut(&raw mut elements_kinds, i) as u8);
            Self::visit_all_typed_array_elements(this, array_buffer, processor, direction, typed_array);
            Self::return_from_builtin(
                this,
                TNode::<Object>::from_t_node_js_any(TypedCodeAssemblerVariable::<JSAny>::value(&raw const (*this).a)),
            );
            i = i.wrapping_add(1);
            __list_iterator::<CodeAssemblerLabel>::inc(&raw mut it);
        }
    }

    pub unsafe fn visit_all_typed_array_elements(
        this: *mut Self,
        mut array_buffer: TNode<JSArrayBuffer>,
        processor: *const function_26,
        direction: ForEachDirection,
        mut typed_array: TNode<JSTypedArray>,
    ) {
        let list = CodeAssemblerVariableList::with_list(
            initializer_list::of(&[
                &raw mut (*this).a as *mut CodeAssemblerVariable,
                &raw mut (*this).k as *mut CodeAssemblerVariable,
            ]),
            CodeAssembler::zone(this as *const CodeAssembler),
        );
        let mut start = CodeAssembler::uint_ptr_constant(this as *mut CodeAssembler, 0);
        let mut end = (*this).len;
        let mut advance_mode = IndexAdvanceMode::Post;
        let mut incr: i32 = 1;
        if matches!(direction, ForEachDirection::Reverse) {
            swap_mut::<TNode<UintPtrT>>(&raw mut start, &raw mut end);
            advance_mode = IndexAdvanceMode::Pre;
            incr = -1;
        }
        TypedCodeAssemblerVariable::<UintPtrT>::assign(&raw mut (*this).k, start);
        // TODO(v8:11111): Only RAB-backed TAs need special handling here since the
        // backing store can shrink mid-iteration. This implementation has an
        // overzealous check for GSAB-backed length-tracking TAs. Then again, the
        // non-RAB/GSAB code also has an overzealous detached check for SABs.
        let mut effective_elements_kind = (*this).source_elements_kind;
        let mut is_rab_gsab = is_rab_gsab_typed_array_elements_kind(effective_elements_kind);
        if is_rab_gsab {
            effective_elements_kind = get_corresponding_non_rab_gsab_elements_kind(effective_elements_kind);
        }
        {
            rt::temp!(t, function<*const __policy_storage, *mut TNode<UintPtrT>>);
            CodeStubAssembler::build_fast_loop_code_assembler_variable_list::<
                UintPtrT,
                { PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 },
            >(
                this as *mut CodeStubAssembler,
                &raw const list,
                start,
                end,
                {
                    function::<*const __policy_storage, *mut TNode<UintPtrT>>::construct::<
                        VisitAllTypedArrayElementsClosure,
                    >(
                        t.p(),
                        VisitAllTypedArrayElementsClosure {
                            this_: this,
                            is_rab_gsab: &raw mut is_rab_gsab,
                            typed_array: &raw mut typed_array,
                            array_buffer: &raw mut array_buffer,
                            effective_elements_kind: &raw mut effective_elements_kind,
                            processor,
                        },
                    );
                    t.live()
                },
                incr,
                CodeStubAssembler::NO_LOOP_UNROLLING,
                advance_mode,
            );
        }
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitAllTypedArrayElementsClosure {
    pub this_: *mut ArrayBuiltinsAssembler,
    pub is_rab_gsab: *mut bool,
    pub typed_array: *mut TNode<JSTypedArray>,
    pub array_buffer: *mut TNode<JSArrayBuffer>,
    pub effective_elements_kind: *mut ElementsKind,
    pub processor: *const function_26,
}

#[cfg(feature = "builtins")]
impl VisitAllTypedArrayElementsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, index: TNode<UintPtrT>) {
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            value = TypedCodeAssemblerVariable::<Object>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
                (*this).this_ as *mut CodeAssembler
            )
        );
        rt::object!(
            detached =
                CodeAssemblerLabel::construct((*this).this_ as *mut CodeAssembler, CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            process =
                CodeAssemblerLabel::construct((*this).this_ as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        if *(*this).is_rab_gsab {
            // If `index` is out of bounds, Get returns undefined.
            CodeStubAssembler::check_is_valid_integer_index(
                (*this).this_ as *mut CodeStubAssembler,
                *(*this).typed_array,
                index,
                detached,
            );
        } else {
            CodeAssembler::goto_if(
                (*this).this_ as *mut CodeAssembler,
                TNode::<IntegralT>::from_t_node(TorqueGeneratedExportedMacrosAssembler::IsDetachedBuffer(
                    &raw mut (*(*this).this_).base.base_torque_generated_exported_macros_assembler,
                    *(*this).array_buffer,
                )),
                detached,
                GotoHint::None,
            );
        }
        let data_ptr = CodeStubAssembler::load_js_typed_array_data_ptr(
            (*this).this_ as *mut CodeStubAssembler,
            *(*this).typed_array,
        );
        TypedCodeAssemblerVariable::<Object>::assign(
            value,
            TNode::<Object>::from_t_node_numeric(CodeStubAssembler::load_fixed_typed_array_element_as_tagged(
                (*this).this_ as *mut CodeStubAssembler,
                data_ptr,
                index,
                *(*this).effective_elements_kind,
            )),
        );
        CodeAssembler::goto((*this).this_ as *mut CodeAssembler, process);
        bind_4!(this, detached);
        TypedCodeAssemblerVariable::<Object>::assign(
            value,
            TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                (*this).this_ as *mut CodeStubAssembler,
            )),
        );
        CodeAssembler::goto((*this).this_ as *mut CodeAssembler, process);
        bind_4!(this, process);
        TypedCodeAssemblerVariable::<UintPtrT>::assign(&raw mut (*(*this).this_).k, index);
        TypedCodeAssemblerVariable::<JSAny>::assign(
            &raw mut (*(*this).this_).a,
            function_26::call_object(
                (*this).processor,
                (*this).this_,
                TypedCodeAssemblerVariable::<Object>::value(value),
                index,
            ),
        );
    }
}

#[cfg(feature = "builtins")]
rt::forward!(VisitAllTypedArrayElementsClosure as CallWithArgs<TNode<UintPtrT>, ()>: call(this: *const Self, index: TNode<UintPtrT>) = Self::call);

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayPrototypePopAssembler {
    pub base: CodeStubAssembler,
}

#[cfg(feature = "builtins")]
impl ArrayPrototypePopAssembler {
    pub unsafe fn generate_array_prototype_pop_impl(this: *mut Self) {
        let argc = Self::unchecked_parameter(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_69::JSActualArgumentsCount,
        );
        let context = Self::parameter(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_69::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_673_VALUE.p() }),
        );
        rt::local!(args = CodeStubArguments::construct_int32_t(this as *mut CodeStubAssembler, argc));
        let receiver = TNode::<Object>::from_t_node_js_any(CodeStubArguments::get_receiver(args));
        rt::object!(
            runtime = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            fast = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        // Only pop in this stub if
        // 1) the array has fast elements
        // 2) the length is writable,
        // 3) the elements backing store isn't copy-on-write,
        // 4) we aren't supposed to shrink the backing store.

        // 1) Check that the array has fast elements.
        TorqueGeneratedExportedMacrosAssembler::BranchIfFastJSArray(
            &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
            receiver,
            context,
            fast,
            runtime,
        );
        bind!(this, fast);
        {
            let array_receiver = <CodeAssemblerCheckedNode<Object, true>>::to_js_array_t_node(
                &mut CodeAssembler::cast_t_node::<Object>(
                    &raw mut (*this).base.base_code_assembler,
                    receiver,
                    rt::EMPTY.as_ptr(),
                ),
            );
            let length = CodeStubAssembler::load_and_untag_to_word32_object_field(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_js_array(array_receiver),
                offset_of!(JSArray, length) as i32,
            );
            rt::object!(
                pop_and_return_undefined = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                return_undefined = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                fast_elements = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            // 2) Ensure that the length is writable.
            TorqueGeneratedExportedMacrosAssembler::EnsureArrayLengthWritable(
                &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                context,
                CodeStubAssembler::load_map(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::from_t_node_js_array(array_receiver),
                ),
                runtime,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_int32_t(length),
                    TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                        &raw mut (*this).base.base_code_assembler,
                        0,
                    )),
                )),
                return_undefined,
                GotoHint::None,
            );
            // 3) Check that the elements backing store isn't copy-on-write.
            let elements = CodeStubAssembler::load_elements(
                this as *mut CodeStubAssembler,
                TNode::<JSObject>::from_t_node_js_array(array_receiver),
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                    this as *mut CodeStubAssembler,
                    TNode::<UnionHeapObject>::from_t_node_map(CodeStubAssembler::load_map(
                        this as *mut CodeStubAssembler,
                        TNode::<HeapObject>::from_t_node_fixed_array_base(elements),
                    )),
                    TNode::<UnionHeapObject>::from_t_node_map_read_only(
                        CodeStubAssembler::fixed_cow_array_map_constant(this as *mut CodeStubAssembler),
                    ),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1619_VALUE.p() }),
                )),
                runtime,
                GotoHint::None,
            );
            let new_length = CodeAssembler::int32_sub(
                &raw mut (*this).base.base_code_assembler,
                length,
                CodeAssembler::int32_constant(&raw mut (*this).base.base_code_assembler, 1),
            );
            // 4) Check that we're not supposed to shrink the backing store, as
            //    implemented in elements.cc:ElementsAccessorBase::SetLengthImpl.
            let capacity =
                CodeStubAssembler::load_fixed_array_base_length_as_uint32(this as *mut CodeStubAssembler, elements);
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::int32_less_than(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_add(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssembler::int32_add(&raw mut (*this).base.base_code_assembler, new_length, new_length),
                        CodeAssembler::int32_constant(
                            &raw mut (*this).base.base_code_assembler,
                            JSObject::MIN_ADDED_ELEMENTS_CAPACITY as i32,
                        ),
                    )),
                    TNode::<Word32T>::from_t_node_uint32_t(capacity),
                )),
                runtime,
                GotoHint::None,
            );
            let new_length_intptr =
                CodeStubAssembler::change_positive_int32_to_int_ptr(this as *mut CodeStubAssembler, new_length);
            CodeStubAssembler::store_object_field_no_write_barrier_i32::<
                Smi,
                { MachineRepresentationOf::<Smi>::VALUE as u8 },
            >(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_js_array(array_receiver),
                offset_of!(JSArray, length) as i32,
                CodeStubAssembler::smi_tag(this as *mut CodeStubAssembler, new_length_intptr),
            );
            let elements_kind = CodeStubAssembler::load_elements_kind(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_js_array(array_receiver),
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::int32_less_than_or_equal(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_int32_t(elements_kind),
                    TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                        &raw mut (*this).base.base_code_assembler,
                        ElementsKind::TERMINAL_FAST_ELEMENTS_KIND as i32,
                    )),
                )),
                fast_elements,
                GotoHint::None,
            );
            let elements_known_double_array = CodeAssembler::reinterpret_cast::<FixedDoubleArray>(
                &raw mut (*this).base.base_code_assembler,
                elements.to_node_ptr(),
            );
            let value = CodeStubAssembler::load_fixed_double_array_element(
                this as *mut CodeStubAssembler,
                elements_known_double_array,
                new_length_intptr,
                pop_and_return_undefined,
                return_undefined,
                MachineType::Float64(),
            );
            CodeStubAssembler::store_fixed_double_array_hole(
                this as *mut CodeStubAssembler,
                elements_known_double_array,
                new_length_intptr,
            );
            CodeStubArguments::pop_and_return(
                args,
                TNode::<JSAny>::from_t_node_heap_number(CodeStubAssembler::allocate_heap_number_with_value(
                    this as *mut CodeStubAssembler,
                    value,
                )),
            );
            bind!(this, pop_and_return_undefined);
            CodeStubAssembler::store_fixed_double_array_hole(
                this as *mut CodeStubAssembler,
                elements_known_double_array,
                new_length_intptr,
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, return_undefined);
            bind!(this, fast_elements);
            let elements_known_fixed_array = <CodeAssemblerCheckedNode<FixedArrayBase, true>>::to_fixed_array_t_node(
                &mut CodeAssembler::cast_t_node::<FixedArrayBase>(
                    &raw mut (*this).base.base_code_assembler,
                    elements,
                    rt::EMPTY.as_ptr(),
                ),
            );
            let value = CodeStubAssembler::load_fixed_array_element_t_node::<IntPtrT>(
                this as *mut CodeStubAssembler,
                elements_known_fixed_array,
                new_length_intptr,
                0,
                CheckBounds::Always,
            );
            CodeStubAssembler::store_fixed_array_element_t_node_object::<IntPtrT>(
                this as *mut CodeStubAssembler,
                elements_known_fixed_array,
                new_length_intptr,
                TNode::<Object>::from_t_node_the_hole_read_only(CodeStubAssembler::the_hole_constant(
                    this as *mut CodeStubAssembler,
                )),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
                0,
                CheckBounds::Always,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                    this as *mut CodeStubAssembler,
                    TNode::<UnionHeapObject>::from_t_node_object(value),
                    TNode::<UnionHeapObject>::from_t_node_the_hole_read_only(CodeStubAssembler::the_hole_constant(
                        this as *mut CodeStubAssembler,
                    )),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1852_VALUE.p() }),
                )),
                return_undefined,
                GotoHint::None,
            );
            CodeStubArguments::pop_and_return(
                args,
                <CodeAssemblerCheckedNode<Object, true>>::to_js_any_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                    &raw mut (*this).base.base_code_assembler,
                    value,
                    rt::EMPTY.as_ptr(),
                )),
            );
            bind!(this, return_undefined);
            CodeStubArguments::pop_and_return(
                args,
                TNode::<JSAny>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                    this as *mut CodeStubAssembler,
                )),
            );
        }
        bind!(this, runtime);
        // We are not using Parameter(Descriptor::JSTarget) and loading the value
        // from the current frame here in order to reduce register pressure on the
        // fast path.
        let target = TorqueGeneratedExportedMacrosAssembler::LoadTargetFromFrame(
            &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
        );
        CodeAssembler::tail_call_js_builtin(
            &raw mut (*this).base.base_code_assembler,
            builtin::ArrayPop,
            TNode::<Object>::from_t_node_context(context),
            TNode::<Object>::from_t_node_js_function(target),
            TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                this as *mut CodeStubAssembler,
            )),
            argc,
            CodeStubAssembler::invalid_dispatch_handle_constant(this as *mut CodeStubAssembler),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArrayPrototypePop(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ArrayPrototypePopAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ArrayPrototypePop".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            276,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::ArrayPrototypePop);
        ArrayPrototypePopAssembler::generate_array_prototype_pop_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
impl ArrayPrototypePopAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArrayPrototypePopAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayPrototypePopAssembler) { ArrayPrototypePopAssembler::destroy(this) }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayPrototypePushAssembler {
    pub base: CodeStubAssembler,
}

#[cfg(feature = "builtins")]
impl ArrayPrototypePushAssembler {
    pub unsafe fn generate_array_prototype_push_impl(this: *mut Self) {
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            arg_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            default_label = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*this).base.base_code_assembler,
                arg_index as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            smi_transition = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            object_push_pre = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            object_push = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*this).base.base_code_assembler,
                arg_index as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            double_push = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*this).base.base_code_assembler,
                arg_index as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            double_transition = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            holey_double_push = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*this).base.base_code_assembler,
                arg_index as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            holey_double_transition = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            runtime = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        let argc = Self::unchecked_parameter(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_70::JSActualArgumentsCount,
        );
        let context = Self::parameter(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_70::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_984_VALUE.p() }),
        );
        rt::local!(args = CodeStubArguments::construct_int32_t(this as *mut CodeStubAssembler, argc));
        let receiver = TNode::<Object>::from_t_node_js_any(CodeStubArguments::get_receiver(args));
        rt::object!(
            fast = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        TorqueGeneratedExportedMacrosAssembler::BranchIfFastJSArray(
            &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
            receiver,
            context,
            fast,
            runtime,
        );
        bind!(this, fast);
        let array_receiver =
            <CodeAssemblerCheckedNode<Object, true>>::to_js_array_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                receiver,
                rt::EMPTY.as_ptr(),
            ));
        TypedCodeAssemblerVariable::<IntPtrT>::assign(
            arg_index,
            CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 0),
        );
        let kind = CodeStubAssembler::ensure_array_pushable(
            this as *mut CodeStubAssembler,
            context,
            CodeStubAssembler::load_map(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_js_array(array_receiver),
            ),
            runtime,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_elements_kind_greater_than(
                this as *mut CodeStubAssembler,
                kind,
                ElementsKind::HOLEY_SMI_ELEMENTS,
            )),
            object_push_pre,
            GotoHint::None,
        );
        let new_length = CodeStubAssembler::build_append_js_array_code_stub_arguments(
            this as *mut CodeStubAssembler,
            ElementsKind::PACKED_SMI_ELEMENTS,
            array_receiver,
            args,
            arg_index,
            smi_transition,
        );
        CodeStubArguments::pop_and_return(args, TNode::<JSAny>::from_t_node_smi(new_length));
        // If the argument is not a smi, then use a heavyweight set_property to
        // transition the array for only the single next element. If the argument is
        // a smi, the failure is due to some other reason and we should fall back on
        // the most generic implementation for the rest of the array.
        bind!(this, smi_transition);
        let arg = TNode::<Object>::from_t_node_js_any(CodeStubArguments::at_index(
            args,
            TypedCodeAssemblerVariable::<IntPtrT>::value(arg_index),
        ));
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                this as *mut CodeStubAssembler,
                TNode::<MaybeObject>::from_t_node_object(arg),
            )),
            default_label,
            GotoHint::None,
        );
        let length = TorqueGeneratedExportedMacrosAssembler::LoadJSArrayLength(
            &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
            array_receiver,
        );
        // TODO(danno): Use the keyed_store_generic stub here when possible,
        // calling into the runtime to do the elements transition is overkill.
        CodeStubAssembler::set_property_strict(
            this as *mut CodeStubAssembler,
            context,
            TNode::<JSAny>::from_t_node_js_array(array_receiver),
            TNode::<Object>::from_t_node_number(length),
            arg,
        );
        CodeStubAssembler::increment::<IntPtrT>(this as *mut CodeStubAssembler, arg_index, 1);
        // The runtime set_property call could have converted the array to dictionary
        // mode, which must be detected to abort the fast-path.
        let elements_kind = CodeStubAssembler::load_elements_kind(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_array(array_receiver),
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_int32_t(elements_kind),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    ElementsKind::DICTIONARY_ELEMENTS as i32,
                )),
            )),
            default_label,
            GotoHint::None,
        );
        CodeStubAssembler::goto_if_not_number_or_undefined(this as *mut CodeStubAssembler, arg, object_push);
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_elements_kind_greater_than(
                this as *mut CodeStubAssembler,
                elements_kind,
                ElementsKind::PACKED_DOUBLE_ELEMENTS,
            )),
            holey_double_push,
            double_push,
            BranchHint::None,
        );
        bind!(this, object_push_pre);
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_int32_t(kind),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    ElementsKind::HOLEY_DOUBLE_ELEMENTS as i32,
                )),
            )),
            holey_double_push,
            GotoHint::None,
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_elements_kind_greater_than(
                this as *mut CodeStubAssembler,
                kind,
                ElementsKind::HOLEY_ELEMENTS,
            )),
            double_push,
            object_push,
            BranchHint::None,
        );
        bind!(this, object_push);
        let new_length = CodeStubAssembler::build_append_js_array_code_stub_arguments(
            this as *mut CodeStubAssembler,
            ElementsKind::PACKED_ELEMENTS,
            array_receiver,
            args,
            arg_index,
            default_label,
        );
        CodeStubArguments::pop_and_return(args, TNode::<JSAny>::from_t_node_smi(new_length));
        bind!(this, double_push);
        let new_length = CodeStubAssembler::build_append_js_array_code_stub_arguments(
            this as *mut CodeStubAssembler,
            ElementsKind::PACKED_DOUBLE_ELEMENTS,
            array_receiver,
            args,
            arg_index,
            double_transition,
        );
        CodeStubArguments::pop_and_return(args, TNode::<JSAny>::from_t_node_smi(new_length));
        // If the argument is not a double, then use a heavyweight set_property to
        // transition the array for only the single next element. If the argument is
        // a double, the failure is due to some other reason and we should fall back
        // on the most generic implementation for the rest of the array.
        bind!(this, double_transition);
        let arg = TNode::<Object>::from_t_node_js_any(CodeStubArguments::at_index(
            args,
            TypedCodeAssemblerVariable::<IntPtrT>::value(arg_index),
        ));
        CodeStubAssembler::goto_if_number(this as *mut CodeStubAssembler, arg, default_label);
        let length = TorqueGeneratedExportedMacrosAssembler::LoadJSArrayLength(
            &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
            array_receiver,
        );
        // TODO(danno): Use the keyed_store_generic stub here when possible,
        // calling into the runtime to do the elements transition is overkill.
        CodeStubAssembler::set_property_strict(
            this as *mut CodeStubAssembler,
            context,
            TNode::<JSAny>::from_t_node_js_array(array_receiver),
            TNode::<Object>::from_t_node_number(length),
            arg,
        );
        CodeStubAssembler::increment::<IntPtrT>(this as *mut CodeStubAssembler, arg_index, 1);
        // The runtime set_property call could have converted the array to dictionary
        // mode, which must be detected to abort the fast-path.
        let elements_kind = CodeStubAssembler::load_elements_kind(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_array(array_receiver),
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_int32_t(elements_kind),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    ElementsKind::DICTIONARY_ELEMENTS as i32,
                )),
            )),
            default_label,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_int32_t(elements_kind),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    ElementsKind::HOLEY_DOUBLE_ELEMENTS as i32,
                )),
            )),
            holey_double_push,
            GotoHint::None,
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, object_push);
        bind!(this, holey_double_push);
        let new_length = CodeStubAssembler::build_append_js_array_code_stub_arguments(
            this as *mut CodeStubAssembler,
            ElementsKind::HOLEY_DOUBLE_ELEMENTS,
            array_receiver,
            args,
            arg_index,
            holey_double_transition,
        );
        CodeStubArguments::pop_and_return(args, TNode::<JSAny>::from_t_node_smi(new_length));
        // If the argument is not a double, then use a heavyweight set_property to
        // transition the array for only the single next element. If the argument is
        // a double, the failure is due to some other reason and we should fall back
        // on the most generic implementation for the rest of the array.
        bind!(this, holey_double_transition);
        let arg = TNode::<Object>::from_t_node_js_any(CodeStubArguments::at_index(
            args,
            TypedCodeAssemblerVariable::<IntPtrT>::value(arg_index),
        ));
        CodeStubAssembler::goto_if_number_or_undefined(this as *mut CodeStubAssembler, arg, default_label);
        let length = TorqueGeneratedExportedMacrosAssembler::LoadJSArrayLength(
            &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
            array_receiver,
        );
        // TODO(danno): Use the keyed_store_generic stub here when possible,
        // calling into the runtime to do the elements transition is overkill.
        CodeStubAssembler::set_property_strict(
            this as *mut CodeStubAssembler,
            context,
            TNode::<JSAny>::from_t_node_js_array(array_receiver),
            TNode::<Object>::from_t_node_number(length),
            arg,
        );
        CodeStubAssembler::increment::<IntPtrT>(this as *mut CodeStubAssembler, arg_index, 1);
        // The runtime set_property call could have converted the array to dictionary
        // mode, which must be detected to abort the fast-path.
        let elements_kind = CodeStubAssembler::load_elements_kind(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_array(array_receiver),
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_int32_t(elements_kind),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    ElementsKind::DICTIONARY_ELEMENTS as i32,
                )),
            )),
            default_label,
            GotoHint::None,
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, object_push);
        // Fallback that stores un-processed arguments using the full, heavyweight
        // set_property machinery.
        bind!(this, default_label);
        {
            rt::temp!(t, function<*const __policy_storage, *mut TNode<JSAny>>);
            function::<*const __policy_storage, *mut TNode<JSAny>>::construct::<GenerateArrayPrototypePushImplClosure>(
                t.p(),
                GenerateArrayPrototypePushImplClosure { this_: this, array_receiver, context },
            );
            CodeStubArguments::for_each(
                args,
                t.live(),
                TypedCodeAssemblerVariable::<IntPtrT>::value(arg_index),
                TNode::<IntPtrT>::new(),
            );
        }
        CodeStubArguments::pop_and_return(
            args,
            TNode::<JSAny>::from_t_node_number(TorqueGeneratedExportedMacrosAssembler::LoadJSArrayLength(
                &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                array_receiver,
            )),
        );
        bind!(this, runtime);
        // We are not using Parameter(Descriptor::JSTarget) and loading the value
        // from the current frame here in order to reduce register pressure on the
        // fast path.
        let target = TorqueGeneratedExportedMacrosAssembler::LoadTargetFromFrame(
            &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
        );
        CodeAssembler::tail_call_js_builtin(
            &raw mut (*this).base.base_code_assembler,
            builtin::ArrayPush,
            TNode::<Object>::from_t_node_context(context),
            TNode::<Object>::from_t_node_js_function(target),
            TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                this as *mut CodeStubAssembler,
            )),
            argc,
            CodeStubAssembler::invalid_dispatch_handle_constant(this as *mut CodeStubAssembler),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArrayPrototypePush(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ArrayPrototypePushAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ArrayPrototypePush".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            383,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::ArrayPrototypePush);
        ArrayPrototypePushAssembler::generate_array_prototype_push_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateArrayPrototypePushImplClosure {
    pub this_: *mut ArrayPrototypePushAssembler,
    pub array_receiver: TNode<JSArray>,
    pub context: TNode<Context>,
}

#[cfg(feature = "builtins")]
impl GenerateArrayPrototypePushImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, arg: TNode<Object>) {
        let length = TorqueGeneratedExportedMacrosAssembler::LoadJSArrayLength(
            &raw mut (*(*this).this_).base.base_torque_generated_exported_macros_assembler,
            (*this).array_receiver,
        );
        CodeStubAssembler::set_property_strict(
            (*this).this_ as *mut CodeStubAssembler,
            (*this).context,
            TNode::<JSAny>::from_t_node_js_array((*this).array_receiver),
            TNode::<Object>::from_t_node_number(length),
            arg,
        );
    }
}

#[cfg(feature = "builtins")]
impl ArrayPrototypePushAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArrayPrototypePushAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayPrototypePushAssembler) { ArrayPrototypePushAssembler::destroy(this) }
}

#[cfg(feature = "builtins")]
rt::forward!(GenerateArrayPrototypePushImplClosure as CallWithRet<TNode<Object>>: call(this: *const Self, arg: TNode<Object>) = Self::call);

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ExtractFastJSArray(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ExtractFastJSArrayAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ExtractFastJSArray".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            557,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::ExtractFastJSArray);
        ExtractFastJSArrayAssembler::generate_extract_fast_js_array_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExtractFastJSArrayAssembler {
    pub base: ArrayBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl ExtractFastJSArrayAssembler {
    pub unsafe fn generate_extract_fast_js_array_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_18::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_734_VALUE.p() }),
        );
        let array = Self::parameter::<JSArray>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_18::Source,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_995_VALUE.p() }),
        );
        let begin = CodeStubAssembler::smi_to_b_int(
            this as *mut CodeStubAssembler,
            Self::parameter::<Smi>(
                this,
                ArrayIncludesHoleyDoublesDescriptorParameterIndices_18::Begin,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1386_VALUE.p() }),
            ),
        );
        let count = CodeStubAssembler::smi_to_b_int(
            this as *mut CodeStubAssembler,
            Self::parameter::<Smi>(
                this,
                ArrayIncludesHoleyDoublesDescriptorParameterIndices_18::Count,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_873_VALUE.p() }),
            ),
        );
        CodeAssembler::return_(
            this as *mut CodeAssembler,
            TNode::<Object>::from_t_node_js_array(CodeStubAssembler::extract_fast_js_array(
                this as *mut CodeStubAssembler,
                context,
                array,
                begin,
                count,
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ArrayBuiltinsAssembler::destroy(this as *mut ArrayBuiltinsAssembler); }
}

pub trait Parameter<T>: Sized {
    unsafe fn parameter(this: *mut CodeAssembler, value: i32, loc: SourceLocation) -> TNode<T>;
}

#[cfg(feature = "builtins")]
impl ExtractFastJSArrayAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayBuiltinsAssembler::construct(this as *mut ArrayBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_18,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(this as *mut CodeAssembler, index as i32, loc)
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ExtractFastJSArrayAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExtractFastJSArrayAssembler) { ExtractFastJSArrayAssembler::destroy(this) }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn CloneFastJSArray(state: *mut CodeAssemblerState) {
        rt::object!(assembler = CloneFastJSArrayAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"CloneFastJSArray".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            568,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::CloneFastJSArray);
        CloneFastJSArrayAssembler::generate_clone_fast_js_array_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CloneFastJSArrayAssembler {
    pub base: ArrayBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl CloneFastJSArrayAssembler {
    pub unsafe fn generate_clone_fast_js_array_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_54::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1952_VALUE.p() }),
        );
        let array = Self::parameter::<JSArray>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_54::Source,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_991_VALUE.p() }),
        );
        CodeAssembler::return_(
            this as *mut CodeAssembler,
            TNode::<Object>::from_t_node_js_array(CodeStubAssembler::clone_fast_js_array(
                this as *mut CodeStubAssembler,
                context,
                array,
                optional::<TNode<AllocationSite>>::from_nullopt_t(NULLOPT),
                HoleConversionMode::DontConvert,
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ArrayBuiltinsAssembler::destroy(this as *mut ArrayBuiltinsAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayBuiltinsAssembler::construct(this as *mut ArrayBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_54,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(this as *mut CodeAssembler, index as i32, loc)
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for CloneFastJSArrayAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CloneFastJSArrayAssembler) { CloneFastJSArrayAssembler::destroy(this) }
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
        // This builtin copies the backing store of fast arrays, while converting any
        // holes to undefined.
        // - If there are no holes in the source, its ElementsKind will be preserved. In
        // that case, this builtin should perform as fast as clone_fast_js_array. (In fact,
        // for fast packed arrays, the behavior is equivalent to clone_fast_js_array.)
        // - If there are holes in the source, the ElementsKind of the "copy" will be
        // PACKED_ELEMENTS (such that undefined can be stored).
        rt::object!(assembler = CloneFastJSArrayFillingHolesAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"CloneFastJSArrayFillingHoles".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            587,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::CloneFastJSArrayFillingHoles,
        );
        CloneFastJSArrayFillingHolesAssembler::generate_clone_fast_js_array_filling_holes_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CloneFastJSArrayFillingHolesAssembler {
    pub base: ArrayBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl CloneFastJSArrayFillingHolesAssembler {
    pub unsafe fn generate_clone_fast_js_array_filling_holes_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_55::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_339_VALUE.p() }),
        );
        let array = Self::parameter::<JSArray>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_55::Source,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1539_VALUE.p() }),
        );
        CodeAssembler::return_(
            this as *mut CodeAssembler,
            TNode::<Object>::from_t_node_js_array(CodeStubAssembler::clone_fast_js_array(
                this as *mut CodeStubAssembler,
                context,
                array,
                optional::<TNode<AllocationSite>>::from_nullopt_t(NULLOPT),
                HoleConversionMode::ConvertToUndefined,
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ArrayBuiltinsAssembler::destroy(this as *mut ArrayBuiltinsAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayBuiltinsAssembler::construct(this as *mut ArrayBuiltinsAssembler, state);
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
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_55,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // This builtin copies the backing store of fast arrays, while converting any
        // holes to undefined.
        // - If there are no holes in the source, its ElementsKind will be preserved. In
        // that case, this builtin should perform as fast as clone_fast_js_array. (In fact,
        // for fast packed arrays, the behavior is equivalent to clone_fast_js_array.)
        // - If there are holes in the source, the ElementsKind of the "copy" will be
        // PACKED_ELEMENTS (such that undefined can be stored).
        <CodeAssembler as Parameter<T>>::parameter(this as *mut CodeAssembler, index as i32, loc)
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for CloneFastJSArrayFillingHolesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CloneFastJSArrayFillingHolesAssembler) {
        CloneFastJSArrayFillingHolesAssembler::destroy(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn TypedArrayPrototypeMap(state: *mut CodeAssemblerState) {
        rt::object!(assembler = TypedArrayPrototypeMapAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"TypedArrayPrototypeMap".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            661,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::TypedArrayPrototypeMap);
        TypedArrayPrototypeMapAssembler::generate_typed_array_prototype_map_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArrayPrototypeMapAssembler {
    pub base: ArrayBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl TypedArrayPrototypeMapAssembler {
    pub unsafe fn generate_typed_array_prototype_map_impl(this: *mut Self) {
        let argc = CodeAssembler::change_int32_to_int_ptr(
            this as *mut CodeAssembler,
            TNode::<Word32T>::from_t_node_int32_t(Self::unchecked_parameter(
                this,
                BuiltinArrayIncludesInterfaceDescriptorParameterIndices_124::JSActualArgumentsCount,
            )),
        );
        rt::local!(args = CodeStubArguments::construct(this as *mut CodeStubAssembler, argc));
        let context = Self::parameter(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_124::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1101_VALUE.p() }),
        );
        let receiver = CodeStubArguments::get_receiver(args);
        let callbackfn = CodeStubArguments::get_optional_argument_value_i32(args, 0);
        let this_arg = CodeStubArguments::get_optional_argument_value_i32(args, 1);
        ArrayBuiltinsAssembler::init_iterating_array_builtin_body(
            this as *mut ArrayBuiltinsAssembler,
            context,
            receiver,
            TNode::<Object>::from_t_node_js_any(callbackfn),
            this_arg,
            argc,
        );
        {
            rt::temp!(t, function<*const __policy_storage, *mut ArrayBuiltinsAssembler>);
            rt::temp!(t_2, function_26);
            ArrayBuiltinsAssembler::generate_iterating_typed_array_builtin_body(
                this as *mut ArrayBuiltinsAssembler,
                c"%TypedArray%.prototype.map".as_ptr(),
                {
                    function::<*const __policy_storage, *mut ArrayBuiltinsAssembler>::construct::<rt::MemberFn>(
                        t.p(),
                        rt::MemberFn::new(
                            ArrayBuiltinsAssembler::typed_array_map_result_generator
                                as unsafe fn(*mut ArrayBuiltinsAssembler),
                        ),
                    );
                    t.live()
                },
                {
                    function_26::construct::<rt::MemberFn>(
                        t_2.p(),
                        rt::MemberFn::new(
                            ArrayBuiltinsAssembler::typed_array_map_processor_plain
                                as unsafe fn(*mut ArrayBuiltinsAssembler, usize, usize) -> TNode<JSAny>,
                        ),
                    );
                    t_2.live()
                },
                ForEachDirection::Forward,
            );
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ArrayBuiltinsAssembler::destroy(this as *mut ArrayBuiltinsAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayBuiltinsAssembler::construct(this as *mut ArrayBuiltinsAssembler, state);
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for TypedArrayPrototypeMapAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypedArrayPrototypeMapAssembler) { TypedArrayPrototypeMapAssembler::destroy(this) }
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
impl ArrayIncludesIndexofAssembler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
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
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
        (*this).simd_threshold = 48;
        (*this).can_vectorize = true;
    }

    #[inline]
    pub unsafe fn return_if_empty(this: *mut Self, length: TNode<Smi>, value: TNode<Object>) {
        rt::object!(
            done = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::smi_greater_than(
                this as *mut CodeStubAssembler,
                length,
                CodeAssembler::smi_constant_i32(&raw mut (*this).base.base_code_assembler, 0),
            )),
            done,
            GotoHint::None,
        );
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, value);
        bind!(this, done);
    }

    pub unsafe fn generate(this: *mut Self, variant: SearchVariant, argc: TNode<IntPtrT>, context: TNode<Context>) {
        let search_element_arg: i32 = 0;
        let from_index_arg: i32 = 1;
        rt::local!(args = CodeStubArguments::construct(this as *mut CodeStubAssembler, argc));
        let receiver = TNode::<Object>::from_t_node_js_any(CodeStubArguments::get_receiver(args));
        let search_element = TNode::<Object>::from_t_node_js_any(CodeStubArguments::get_optional_argument_value_i32(
            args,
            search_element_arg,
        ));
        let intptr_zero = CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 0);
        rt::object!(
            init_index = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            return_not_found = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            call_runtime = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        // Take slow path if not a JSArray, if retrieving elements requires
        // traversing prototype, or if access checks are required.
        TorqueGeneratedExportedMacrosAssembler::BranchIfFastJSArrayForRead(
            &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
            receiver,
            context,
            init_index,
            call_runtime,
        );
        bind!(this, init_index);
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            index_var = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(intptr_zero, &raw mut (*this).base.base_code_assembler)
        );
        let array =
            <CodeAssemblerCheckedNode<Object, true>>::to_js_array_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                receiver,
                rt::EMPTY.as_ptr(),
            ));
        // JSArray length is always a positive Smi for fast arrays.
        let array_length = CodeStubAssembler::load_fast_js_array_length(this as *mut CodeStubAssembler, array);
        let array_length_untagged = CodeStubAssembler::positive_smi_untag(this as *mut CodeStubAssembler, array_length);
        {
            // Initialize fromIndex.
            rt::object!(
                is_smi = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                is_nonsmi = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                done = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            // If no fromIndex was passed, default to 0.
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_less_than_or_equal(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(CodeStubArguments::get_length_without_receiver(args)),
                    TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                        &raw mut (*this).base.base_code_assembler,
                        from_index_arg as isize,
                    )),
                )),
                done,
                GotoHint::None,
            );
            let start_from = TNode::<Object>::from_t_node_js_any(CodeStubArguments::at_index_i32(args, from_index_arg));
            // Handle Smis and undefined here and everything else in runtime.
            // We must be very careful with side effects from the to_integer conversion,
            // as the side effects might render previously checked assumptions about
            // the receiver being a fast JSArray and its length invalid.
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                    this as *mut CodeStubAssembler,
                    TNode::<MaybeObject>::from_t_node_object(start_from),
                )),
                is_smi,
                is_nonsmi,
                BranchHint::None,
            );
            bind!(this, is_nonsmi);
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_undefined(
                    this as *mut CodeStubAssembler,
                    start_from,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_11_VALUE.p() }),
                )),
                call_runtime,
                GotoHint::None,
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
            bind!(this, is_smi);
            let intptr_start_from = CodeStubAssembler::smi_untag(
                this as *mut CodeStubAssembler,
                <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                    &raw mut (*this).base.base_code_assembler,
                    start_from,
                    rt::EMPTY.as_ptr(),
                )),
            );
            TypedCodeAssemblerVariable::<IntPtrT>::assign(index_var, intptr_start_from);
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_greater_than_or_equal(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(index_var)),
                    TNode::<WordT>::from_t_node_int_ptr_t(intptr_zero),
                )),
                done,
                GotoHint::None,
            );
            // The fromIndex is negative: add it to the array's length.
            TypedCodeAssemblerVariable::<IntPtrT>::assign(
                index_var,
                CodeAssembler::int_ptr_add(
                    &raw mut (*this).base.base_code_assembler,
                    array_length_untagged,
                    TypedCodeAssemblerVariable::<IntPtrT>::value(index_var),
                ),
            );
            // Clamp negative results at zero.
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_greater_than_or_equal(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(index_var)),
                    TNode::<WordT>::from_t_node_int_ptr_t(intptr_zero),
                )),
                done,
                GotoHint::None,
            );
            TypedCodeAssemblerVariable::<IntPtrT>::assign(index_var, intptr_zero);
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
            bind!(this, done);
        }
        // Fail early if startIndex >= array.length.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_greater_than_or_equal(
                &raw mut (*this).base.base_code_assembler,
                TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(index_var)),
                TNode::<WordT>::from_t_node_int_ptr_t(array_length_untagged),
            )),
            return_not_found,
            GotoHint::None,
        );
        rt::object!(
            if_smi = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_smiorobjects = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_packed_doubles = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_holey_doubles = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let elements_kind = CodeStubAssembler::load_elements_kind(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_array(array),
        );
        let elements = CodeStubAssembler::load_elements(
            this as *mut CodeStubAssembler,
            TNode::<JSObject>::from_t_node_js_array(array),
        );
        const { assert!(ElementsKind::PACKED_SMI_ELEMENTS as i32 == 0) };
        const { assert!(ElementsKind::HOLEY_SMI_ELEMENTS as i32 == 1) };
        const { assert!(ElementsKind::PACKED_ELEMENTS as i32 == 2) };
        const { assert!(ElementsKind::HOLEY_ELEMENTS as i32 == 3) };
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_elements_kind_less_than_or_equal(
                this as *mut CodeStubAssembler,
                elements_kind,
                ElementsKind::HOLEY_SMI_ELEMENTS,
            )),
            if_smi,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_elements_kind_less_than_or_equal(
                this as *mut CodeStubAssembler,
                elements_kind,
                ElementsKind::HOLEY_ELEMENTS,
            )),
            if_smiorobjects,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::elements_kind_equal(
                this as *mut CodeStubAssembler,
                elements_kind,
                CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    ElementsKind::PACKED_DOUBLE_ELEMENTS as i32,
                ),
            )),
            if_packed_doubles,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::elements_kind_equal(
                this as *mut CodeStubAssembler,
                elements_kind,
                CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    ElementsKind::HOLEY_DOUBLE_ELEMENTS as i32,
                ),
            )),
            if_holey_doubles,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_elements_kind_less_than_or_equal(
                this as *mut CodeStubAssembler,
                elements_kind,
                ElementsKind::LAST_ANY_NONEXTENSIBLE_ELEMENTS_KIND,
            )),
            if_smiorobjects,
            GotoHint::None,
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, return_not_found);
        bind!(this, if_smi);
        let builtin: Builtin = if matches!(variant, SearchVariant::Includes) {
            builtin::ArrayIncludesSmi
        } else {
            builtin::ArrayIndexOfSmi
        };
        let result = CodeAssembler::call_builtin_t_node_builtin::<FixedArrayBase, Object, Smi, Smi, JSAny>(
            &raw mut (*this).base.base_code_assembler,
            builtin,
            TNode::<Object>::from_t_node_context(context),
            elements,
            search_element,
            array_length,
            CodeStubAssembler::smi_tag(
                this as *mut CodeStubAssembler,
                TypedCodeAssemblerVariable::<IntPtrT>::value(index_var),
            ),
        );
        CodeStubArguments::pop_and_return(args, result);
        bind!(this, if_smiorobjects);
        let builtin: Builtin = if matches!(variant, SearchVariant::Includes) {
            builtin::ArrayIncludesSmiOrObject
        } else {
            builtin::ArrayIndexOfSmiOrObject
        };
        let result = CodeAssembler::call_builtin_t_node_builtin::<FixedArrayBase, Object, Smi, Smi, JSAny>(
            &raw mut (*this).base.base_code_assembler,
            builtin,
            TNode::<Object>::from_t_node_context(context),
            elements,
            search_element,
            array_length,
            CodeStubAssembler::smi_tag(
                this as *mut CodeStubAssembler,
                TypedCodeAssemblerVariable::<IntPtrT>::value(index_var),
            ),
        );
        CodeStubArguments::pop_and_return(args, result);
        bind!(this, if_packed_doubles);
        let builtin: Builtin = if matches!(variant, SearchVariant::Includes) {
            builtin::ArrayIncludesPackedDoubles
        } else {
            builtin::ArrayIndexOfPackedDoubles
        };
        let result = CodeAssembler::call_builtin_t_node_builtin::<FixedArrayBase, Object, Smi, Smi, JSAny>(
            &raw mut (*this).base.base_code_assembler,
            builtin,
            TNode::<Object>::from_t_node_context(context),
            elements,
            search_element,
            array_length,
            CodeStubAssembler::smi_tag(
                this as *mut CodeStubAssembler,
                TypedCodeAssemblerVariable::<IntPtrT>::value(index_var),
            ),
        );
        CodeStubArguments::pop_and_return(args, result);
        bind!(this, if_holey_doubles);
        let builtin: Builtin = if matches!(variant, SearchVariant::Includes) {
            builtin::ArrayIncludesHoleyDoubles
        } else {
            builtin::ArrayIndexOfHoleyDoubles
        };
        let result = CodeAssembler::call_builtin_t_node_builtin::<FixedArrayBase, Object, Smi, Smi, JSAny>(
            &raw mut (*this).base.base_code_assembler,
            builtin,
            TNode::<Object>::from_t_node_context(context),
            elements,
            search_element,
            array_length,
            CodeStubAssembler::smi_tag(
                this as *mut CodeStubAssembler,
                TypedCodeAssemblerVariable::<IntPtrT>::value(index_var),
            ),
        );
        CodeStubArguments::pop_and_return(args, result);
        bind!(this, return_not_found);
        if matches!(variant, SearchVariant::Includes) {
            CodeStubArguments::pop_and_return(
                args,
                TNode::<JSAny>::from_t_node_false_read_only(CodeStubAssembler::false_constant(
                    this as *mut CodeStubAssembler,
                )),
            );
        } else {
            CodeStubArguments::pop_and_return(
                args,
                TNode::<JSAny>::from_t_node_number(CodeAssembler::number_constant(
                    &raw mut (*this).base.base_code_assembler,
                    -1.0,
                )),
            );
        }
        bind!(this, call_runtime);
        let start_from = TNode::<Object>::from_t_node_js_any(CodeStubArguments::get_optional_argument_value_i32(
            args,
            from_index_arg,
        ));
        let function: FunctionId = if matches!(variant, SearchVariant::Includes) {
            FunctionId::ArrayIncludes_Slow
        } else {
            FunctionId::ArrayIndexOf
        };
        CodeStubArguments::pop_and_return(
            args,
            CodeAssembler::call_runtime_object_object::<JSArray, JSAny>(
                &raw mut (*this).base.base_code_assembler,
                function,
                TNode::<Object>::from_t_node_context(context),
                array,
                search_element,
                start_from,
            ),
        );
    }

    pub unsafe fn generate_smi_or_object(
        this: *mut Self,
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
            >(
                CodeStubAssembler::smi_untag(this as *mut CodeStubAssembler, from_index),
                &raw mut (*this).base.base_code_assembler
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<Float64T>,
            search_num = TypedCodeAssemblerVariable::<Float64T>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_FLOAT64_T as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        let array_length_untagged = CodeStubAssembler::positive_smi_untag(this as *mut CodeStubAssembler, array_length);
        rt::object!(
            ident_loop = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*this).base.base_code_assembler,
                index_var as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            heap_num_loop = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*this).base.base_code_assembler,
                search_num as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            string_loop = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            bigint_loop = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*this).base.base_code_assembler,
                index_var as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            undef_loop = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*this).base.base_code_assembler,
                index_var as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            not_smi = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            not_heap_num = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            return_found = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            return_not_found = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                this as *mut CodeStubAssembler,
                TNode::<MaybeObject>::from_t_node_object(search_element),
            )),
            not_smi,
            GotoHint::None,
        );
        TypedCodeAssemblerVariable::<Float64T>::assign(
            search_num,
            CodeStubAssembler::smi_to_float64(
                this as *mut CodeStubAssembler,
                CodeAssembler::unchecked_cast_t_node::<Object, Smi>(
                    &raw mut (*this).base.base_code_assembler,
                    search_element,
                ),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, heap_num_loop);
        bind!(this, not_smi);
        let ho_search_element = CodeAssembler::unchecked_cast_t_node::<Object, HeapObject>(
            &raw mut (*this).base.base_code_assembler,
            search_element,
        );
        if matches!(variant, SearchVariant::Includes) {
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_undefined(
                    this as *mut CodeStubAssembler,
                    TNode::<Object>::from_t_node_heap_object(ho_search_element),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_399_VALUE.p() }),
                )),
                undef_loop,
                GotoHint::None,
            );
        }
        let map = CodeStubAssembler::load_map(this as *mut CodeStubAssembler, ho_search_element);
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_heap_number_map(
                this as *mut CodeStubAssembler,
                TNode::<Object>::from_t_node_map(map),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_513_VALUE.p() }),
            )),
            not_heap_num,
            GotoHint::None,
        );
        TypedCodeAssemblerVariable::<Float64T>::assign(
            search_num,
            CodeStubAssembler::load_heap_number_value(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_heap_number(CodeAssembler::unchecked_cast_t_node::<
                    HeapObject,
                    HeapNumber,
                >(
                    &raw mut (*this).base.base_code_assembler,
                    ho_search_element,
                )),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, heap_num_loop);
        bind!(this, not_heap_num);
        let search_type = CodeStubAssembler::load_map_instance_type(this as *mut CodeStubAssembler, map);
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_string_instance_type(
                this as *mut CodeStubAssembler,
                TNode::<Int32T>::from_t_node_uint16_t(search_type),
            )),
            string_loop,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_bigint_instance_type(
                this as *mut CodeStubAssembler,
                TNode::<Int32T>::from_t_node_uint16_t(search_type),
            )),
            bigint_loop,
            GotoHint::None,
        );
        // Use unique_int32_constant instead of BoolConstant here in order to ensure
        // that the graph structure does not depend on the value of the predicate
        // (BoolConstant uses cached nodes).
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node_int32_t(CodeAssembler::unique_int32_constant(
                &raw mut (*this).base.base_code_assembler,
                (*this).can_vectorize as i32,
            )),
            ident_loop,
            GotoHint::None,
        );
        {
            rt::object!(
                simd_call = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::uint_ptr_less_than(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(array_length_untagged),
                    TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                        &raw mut (*this).base.base_code_assembler,
                        (*this).simd_threshold as isize,
                    )),
                )),
                ident_loop,
                simd_call,
                BranchHint::None,
            );
            bind!(this, simd_call);
            let simd_function = CodeAssembler::external_constant(
                &raw mut (*this).base.base_code_assembler,
                ExternalReference::array_indexof_includes_smi_or_object(),
            );
            let result = CodeAssembler::unchecked_cast::<IntPtrT>(
                &raw mut (*this).base.base_code_assembler,
                CodeAssembler::call_c_function_machine_type_pair_machine_type_optional::<
                    FixedArray,
                    IntPtrT,
                    IntPtrT,
                    Object,
                >(
                    &raw mut (*this).base.base_code_assembler,
                    simd_function.to_node_ptr(),
                    optional::<MachineType>::from_v(MachineType::UintPtr()),
                    make_pair::<MachineType, TNode<FixedArray>>(MachineType::TaggedPointer(), elements),
                    make_pair::<MachineType, TNode<IntPtrT>>(MachineType::UintPtr(), array_length_untagged),
                    make_pair::<MachineType, TNode<IntPtrT>>(
                        MachineType::UintPtr(),
                        TypedCodeAssemblerVariable::<IntPtrT>::value(index_var),
                    ),
                    make_pair::<MachineType, TNode<Object>>(MachineType::TaggedPointer(), search_element),
                ),
            );
            TypedCodeAssemblerVariable::<IntPtrT>::assign(
                index_var,
                CodeAssembler::reinterpret_cast::<IntPtrT>(
                    &raw mut (*this).base.base_code_assembler,
                    result.to_node_ptr(),
                ),
            );
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_less_than(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(index_var)),
                    TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                        &raw mut (*this).base.base_code_assembler,
                        0,
                    )),
                )),
                return_not_found,
                return_found,
                BranchHint::None,
            );
        }
        bind!(this, ident_loop);
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::uint_ptr_less_than(
                &raw mut (*this).base.base_code_assembler,
                TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(index_var)),
                TNode::<WordT>::from_t_node_int_ptr_t(array_length_untagged),
            )),
            return_not_found,
            GotoHint::None,
        );
        let element_k = CodeStubAssembler::unsafe_load_fixed_array_element(
            this as *mut CodeStubAssembler,
            elements,
            TypedCodeAssemblerVariable::<IntPtrT>::value(index_var),
            0,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                this as *mut CodeStubAssembler,
                TNode::<UnionHeapObject>::from_t_node_object(element_k),
                TNode::<UnionHeapObject>::from_t_node_object(search_element),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1693_VALUE.p() }),
            )),
            return_found,
            GotoHint::None,
        );
        CodeStubAssembler::increment::<IntPtrT>(this as *mut CodeStubAssembler, index_var, 1);
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, ident_loop);
        if matches!(variant, SearchVariant::Includes) {
            bind!(this, undef_loop);
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::uint_ptr_less_than(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(index_var)),
                    TNode::<WordT>::from_t_node_int_ptr_t(array_length_untagged),
                )),
                return_not_found,
                GotoHint::None,
            );
            let element_k = CodeStubAssembler::unsafe_load_fixed_array_element(
                this as *mut CodeStubAssembler,
                elements,
                TypedCodeAssemblerVariable::<IntPtrT>::value(index_var),
                0,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_the_hole(
                    this as *mut CodeStubAssembler,
                    element_k,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_83_VALUE.p() }),
                )),
                return_found,
                GotoHint::None,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_undefined(
                    this as *mut CodeStubAssembler,
                    element_k,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1294_VALUE.p() }),
                )),
                return_found,
                GotoHint::None,
            );
            CodeStubAssembler::increment::<IntPtrT>(this as *mut CodeStubAssembler, index_var, 1);
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, undef_loop);
        }
        bind!(this, heap_num_loop);
        {
            rt::object!(
                nan_loop = CodeAssemblerLabel::construct_with_merged_variable(
                    &raw mut (*this).base.base_code_assembler,
                    index_var as *mut CodeAssemblerVariable,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                not_nan_loop = CodeAssemblerLabel::construct_with_merged_variable(
                    &raw mut (*this).base.base_code_assembler,
                    index_var as *mut CodeAssemblerVariable,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            let nan_handling: *mut CodeAssemblerLabel =
                if matches!(variant, SearchVariant::Includes) { nan_loop } else { return_not_found };
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::float64_equal(
                    &raw mut (*this).base.base_code_assembler,
                    TypedCodeAssemblerVariable::<Float64T>::value(search_num),
                    TypedCodeAssemblerVariable::<Float64T>::value(search_num),
                )),
                nan_handling,
                GotoHint::None,
            );
            // Use unique_int32_constant instead of BoolConstant here in order to ensure
            // that the graph structure does not depend on the value of the predicate
            // (BoolConstant uses cached nodes).
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node_int32_t(CodeAssembler::unique_int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    ((*this).can_vectorize && matches!(array_kind, SimpleElementKind::SmiOrHole)) as i32,
                )),
                not_nan_loop,
                GotoHint::None,
            );
            {
                rt::object!(
                    smi_check = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                rt::object!(
                    simd_call = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                CodeAssembler::branch_integral_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeAssembler::uint_ptr_less_than(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<WordT>::from_t_node_int_ptr_t(array_length_untagged),
                        TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                            &raw mut (*this).base.base_code_assembler,
                            (*this).simd_threshold as isize,
                        )),
                    )),
                    not_nan_loop,
                    smi_check,
                    BranchHint::None,
                );
                bind!(this, smi_check);
                CodeAssembler::branch_integral_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                        this as *mut CodeStubAssembler,
                        TNode::<MaybeObject>::from_t_node_object(search_element),
                    )),
                    simd_call,
                    not_nan_loop,
                    BranchHint::None,
                );
                bind!(this, simd_call);
                let simd_function = CodeAssembler::external_constant(
                    &raw mut (*this).base.base_code_assembler,
                    ExternalReference::array_indexof_includes_smi_or_object(),
                );
                let result = CodeAssembler::unchecked_cast::<IntPtrT>(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssembler::call_c_function_machine_type_pair_machine_type_optional::<
                        FixedArray,
                        IntPtrT,
                        IntPtrT,
                        Object,
                    >(
                        &raw mut (*this).base.base_code_assembler,
                        simd_function.to_node_ptr(),
                        optional::<MachineType>::from_v(MachineType::UintPtr()),
                        make_pair::<MachineType, TNode<FixedArray>>(MachineType::TaggedPointer(), elements),
                        make_pair::<MachineType, TNode<IntPtrT>>(MachineType::UintPtr(), array_length_untagged),
                        make_pair::<MachineType, TNode<IntPtrT>>(
                            MachineType::UintPtr(),
                            TypedCodeAssemblerVariable::<IntPtrT>::value(index_var),
                        ),
                        make_pair::<MachineType, TNode<Object>>(MachineType::TaggedPointer(), search_element),
                    ),
                );
                TypedCodeAssemblerVariable::<IntPtrT>::assign(
                    index_var,
                    CodeAssembler::reinterpret_cast::<IntPtrT>(
                        &raw mut (*this).base.base_code_assembler,
                        result.to_node_ptr(),
                    ),
                );
                CodeAssembler::branch_integral_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_less_than(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(index_var)),
                        TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                            &raw mut (*this).base.base_code_assembler,
                            0,
                        )),
                    )),
                    return_not_found,
                    return_found,
                    BranchHint::None,
                );
            }
            bind!(this, not_nan_loop);
            {
                rt::object!(
                    continue_loop = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                rt::object!(
                    element_k_not_smi = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                CodeAssembler::goto_if_not(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeAssembler::uint_ptr_less_than(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(index_var)),
                        TNode::<WordT>::from_t_node_int_ptr_t(array_length_untagged),
                    )),
                    return_not_found,
                    GotoHint::None,
                );
                let element_k = CodeStubAssembler::unsafe_load_fixed_array_element(
                    this as *mut CodeStubAssembler,
                    elements,
                    TypedCodeAssemblerVariable::<IntPtrT>::value(index_var),
                    0,
                );
                CodeAssembler::goto_if_not(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                        this as *mut CodeStubAssembler,
                        TNode::<MaybeObject>::from_t_node_object(element_k),
                    )),
                    element_k_not_smi,
                    GotoHint::None,
                );
                CodeAssembler::branch_integral_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeAssembler::float64_equal(
                        &raw mut (*this).base.base_code_assembler,
                        TypedCodeAssemblerVariable::<Float64T>::value(search_num),
                        CodeStubAssembler::smi_to_float64(
                            this as *mut CodeStubAssembler,
                            <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<
                                Object,
                            >(
                                &raw mut (*this).base.base_code_assembler,
                                element_k,
                                rt::EMPTY.as_ptr(),
                            )),
                        ),
                    )),
                    return_found,
                    continue_loop,
                    BranchHint::None,
                );
                bind!(this, element_k_not_smi);
                let ho_element_k = CodeAssembler::unchecked_cast_t_node::<Object, HeapObject>(
                    &raw mut (*this).base.base_code_assembler,
                    element_k,
                );
                CodeAssembler::goto_if_not(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(TorqueGeneratedExportedMacrosAssembler::IsHeapNumber(
                        &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                        ho_element_k,
                    )),
                    continue_loop,
                    GotoHint::None,
                );
                CodeAssembler::branch_integral_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeAssembler::float64_equal(
                        &raw mut (*this).base.base_code_assembler,
                        TypedCodeAssemblerVariable::<Float64T>::value(search_num),
                        CodeStubAssembler::load_heap_number_value(this as *mut CodeStubAssembler, ho_element_k),
                    )),
                    return_found,
                    continue_loop,
                    BranchHint::None,
                );
                bind!(this, continue_loop);
                CodeStubAssembler::increment::<IntPtrT>(this as *mut CodeStubAssembler, index_var, 1);
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, not_nan_loop);
            }
            // Array.p.includes uses same_value_zero comparisons, where NaN == NaN.
            if matches!(variant, SearchVariant::Includes) {
                bind!(this, nan_loop);
                rt::object!(
                    continue_loop = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                CodeAssembler::goto_if_not(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeAssembler::uint_ptr_less_than(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(index_var)),
                        TNode::<WordT>::from_t_node_int_ptr_t(array_length_untagged),
                    )),
                    return_not_found,
                    GotoHint::None,
                );
                let element_k = CodeStubAssembler::unsafe_load_fixed_array_element(
                    this as *mut CodeStubAssembler,
                    elements,
                    TypedCodeAssemblerVariable::<IntPtrT>::value(index_var),
                    0,
                );
                CodeAssembler::goto_if(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                        this as *mut CodeStubAssembler,
                        TNode::<MaybeObject>::from_t_node_object(element_k),
                    )),
                    continue_loop,
                    GotoHint::None,
                );
                let ho_element_k = CodeAssembler::unchecked_cast_t_node::<Object, HeapObject>(
                    &raw mut (*this).base.base_code_assembler,
                    element_k,
                );
                CodeAssembler::goto_if_not(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(TorqueGeneratedExportedMacrosAssembler::IsHeapNumber(
                        &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                        ho_element_k,
                    )),
                    continue_loop,
                    GotoHint::None,
                );
                CodeStubAssembler::branch_if_float64_is_nan(
                    this as *mut CodeStubAssembler,
                    CodeStubAssembler::load_heap_number_value(this as *mut CodeStubAssembler, ho_element_k),
                    return_found,
                    continue_loop,
                );
                bind!(this, continue_loop);
                CodeStubAssembler::increment::<IntPtrT>(this as *mut CodeStubAssembler, index_var, 1);
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, nan_loop);
            }
        }
        bind!(this, string_loop);
        {
            let search_element_string =
                <CodeAssemblerCheckedNode<Object, true>>::to_string_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                    &raw mut (*this).base.base_code_assembler,
                    search_element,
                    rt::EMPTY.as_ptr(),
                ));
            rt::object!(
                continue_loop = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                next_iteration = CodeAssemblerLabel::construct_with_merged_variable(
                    &raw mut (*this).base.base_code_assembler,
                    index_var as *mut CodeAssemblerVariable,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                slow_compare = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                runtime = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            let search_length =
                CodeStubAssembler::load_string_length_as_word(this as *mut CodeStubAssembler, search_element_string);
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next_iteration);
            bind!(this, next_iteration);
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::uint_ptr_less_than(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(index_var)),
                    TNode::<WordT>::from_t_node_int_ptr_t(array_length_untagged),
                )),
                return_not_found,
                GotoHint::None,
            );
            let element_k = CodeStubAssembler::unsafe_load_fixed_array_element(
                this as *mut CodeStubAssembler,
                elements,
                TypedCodeAssemblerVariable::<IntPtrT>::value(index_var),
                0,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                    this as *mut CodeStubAssembler,
                    TNode::<MaybeObject>::from_t_node_object(element_k),
                )),
                continue_loop,
                GotoHint::None,
            );
            let ho_element_k = CodeAssembler::unchecked_cast_t_node::<Object, HeapObject>(
                &raw mut (*this).base.base_code_assembler,
                element_k,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                    this as *mut CodeStubAssembler,
                    TNode::<UnionHeapObject>::from_t_node_string(search_element_string),
                    TNode::<UnionHeapObject>::from_t_node_heap_object(ho_element_k),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_622_VALUE.p() }),
                )),
                return_found,
                GotoHint::None,
            );
            let element_k_type = CodeStubAssembler::load_instance_type(this as *mut CodeStubAssembler, ho_element_k);
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_string_instance_type(
                    this as *mut CodeStubAssembler,
                    TNode::<Int32T>::from_t_node_uint16_t(element_k_type),
                )),
                continue_loop,
                GotoHint::None,
            );
            let string_element_k = CodeAssembler::unchecked_cast_t_node::<HeapObject, String>(
                &raw mut (*this).base.base_code_assembler,
                ho_element_k,
            );
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_equal(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(search_length),
                    TNode::<WordT>::from_t_node_int_ptr_t(CodeStubAssembler::load_string_length_as_word(
                        this as *mut CodeStubAssembler,
                        string_element_k,
                    )),
                )),
                slow_compare,
                continue_loop,
                BranchHint::None,
            );
            bind!(this, slow_compare);
            rt::object!(
                string_asm =
                    StringBuiltinsAssembler::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler))
            );
            StringBuiltinsAssembler::string_equal_core(
                string_asm,
                search_element_string,
                TNode::<Word32T>::from_t_node_uint16_t(search_type),
                string_element_k,
                TNode::<Word32T>::from_t_node_uint16_t(element_k_type),
                search_length,
                return_found,
                continue_loop,
                runtime,
            );
            bind!(this, runtime);
            let result = CodeAssembler::call_runtime_function_id_2::<String, Object>(
                &raw mut (*this).base.base_code_assembler,
                FunctionId::StringEqual,
                TNode::<Object>::from_t_node_context(context),
                search_element_string,
                element_k,
            );
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                    this as *mut CodeStubAssembler,
                    TNode::<UnionHeapObject>::from_t_node_object(result),
                    TNode::<UnionHeapObject>::from_t_node_true_read_only(CodeStubAssembler::true_constant(
                        this as *mut CodeStubAssembler,
                    )),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_136_VALUE.p() }),
                )),
                return_found,
                continue_loop,
                BranchHint::None,
            );
            bind!(this, continue_loop);
            CodeStubAssembler::increment::<IntPtrT>(this as *mut CodeStubAssembler, index_var, 1);
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next_iteration);
        }
        bind!(this, bigint_loop);
        {
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::uint_ptr_less_than(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(index_var)),
                    TNode::<WordT>::from_t_node_int_ptr_t(array_length_untagged),
                )),
                return_not_found,
                GotoHint::None,
            );
            let element_k = CodeStubAssembler::unsafe_load_fixed_array_element(
                this as *mut CodeStubAssembler,
                elements,
                TypedCodeAssemblerVariable::<IntPtrT>::value(index_var),
                0,
            );
            rt::object!(
                continue_loop = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                    this as *mut CodeStubAssembler,
                    TNode::<MaybeObject>::from_t_node_object(element_k),
                )),
                continue_loop,
                GotoHint::None,
            );
            let ho_element_k = CodeAssembler::unchecked_cast_t_node::<Object, HeapObject>(
                &raw mut (*this).base.base_code_assembler,
                element_k,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_the_hole(
                    this as *mut CodeStubAssembler,
                    TNode::<Object>::from_t_node_heap_object(ho_element_k),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1359_VALUE.p() }),
                )),
                continue_loop,
                GotoHint::None,
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_bigint(
                    this as *mut CodeStubAssembler,
                    ho_element_k,
                )),
                continue_loop,
                GotoHint::None,
            );
            let result = CodeAssembler::call_runtime_function_id_3::<Object>(
                &raw mut (*this).base.base_code_assembler,
                FunctionId::BigIntEqualToBigInt,
                TNode::<Object>::from_t_node_context(context),
                search_element,
                element_k,
            );
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                    this as *mut CodeStubAssembler,
                    TNode::<UnionHeapObject>::from_t_node_object(result),
                    TNode::<UnionHeapObject>::from_t_node_true_read_only(CodeStubAssembler::true_constant(
                        this as *mut CodeStubAssembler,
                    )),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1849_VALUE.p() }),
                )),
                return_found,
                continue_loop,
                BranchHint::None,
            );
            bind!(this, continue_loop);
            CodeStubAssembler::increment::<IntPtrT>(this as *mut CodeStubAssembler, index_var, 1);
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, bigint_loop);
        }
        bind!(this, return_found);
        if matches!(variant, SearchVariant::Includes) {
            CodeAssembler::return_(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Object>::from_t_node_true_read_only(CodeStubAssembler::true_constant(
                    this as *mut CodeStubAssembler,
                )),
            );
        } else {
            CodeAssembler::return_(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Object>::from_t_node_smi(CodeStubAssembler::smi_tag(
                    this as *mut CodeStubAssembler,
                    TypedCodeAssemblerVariable::<IntPtrT>::value(index_var),
                )),
            );
        }
        bind!(this, return_not_found);
        if matches!(variant, SearchVariant::Includes) {
            CodeAssembler::return_(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Object>::from_t_node_false_read_only(CodeStubAssembler::false_constant(
                    this as *mut CodeStubAssembler,
                )),
            );
        } else {
            CodeAssembler::return_(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Object>::from_t_node_number(CodeAssembler::number_constant(
                    &raw mut (*this).base.base_code_assembler,
                    -1.0,
                )),
            );
        }
    }

    pub unsafe fn generate_packed_doubles(
        this: *mut Self,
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
            >(
                CodeStubAssembler::smi_untag(this as *mut CodeStubAssembler, from_index),
                &raw mut (*this).base.base_code_assembler
            )
        );
        let array_length_untagged = CodeStubAssembler::positive_smi_untag(this as *mut CodeStubAssembler, array_length);
        rt::object!(
            nan_loop = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*this).base.base_code_assembler,
                index_var as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            not_nan_case = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            not_nan_loop = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*this).base.base_code_assembler,
                index_var as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            hole_loop = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*this).base.base_code_assembler,
                index_var as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            search_notnan = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            return_found = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            return_not_found = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<Float64T>,
            search_num = TypedCodeAssemblerVariable::<Float64T>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_FLOAT64_T as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        TypedCodeAssemblerVariable::<Float64T>::assign(
            search_num,
            CodeAssembler::float64_constant(&raw mut (*this).base.base_code_assembler, 0.0),
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                this as *mut CodeStubAssembler,
                TNode::<MaybeObject>::from_t_node_object(search_element),
            )),
            search_notnan,
            GotoHint::None,
        );
        TypedCodeAssemblerVariable::<Float64T>::assign(
            search_num,
            CodeStubAssembler::smi_to_float64(
                this as *mut CodeStubAssembler,
                <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                    &raw mut (*this).base.base_code_assembler,
                    search_element,
                    rt::EMPTY.as_ptr(),
                )),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, not_nan_case);
        bind!(this, search_notnan);
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(TorqueGeneratedExportedMacrosAssembler::IsHeapNumber(
                &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                cast_2!(this, search_element),
            )),
            return_not_found,
            GotoHint::None,
        );
        TypedCodeAssemblerVariable::<Float64T>::assign(
            search_num,
            CodeStubAssembler::load_heap_number_value(this as *mut CodeStubAssembler, cast_2!(this, search_element)),
        );
        let nan_handling: *mut CodeAssemblerLabel =
            if matches!(variant, SearchVariant::Includes) { nan_loop } else { return_not_found };
        CodeStubAssembler::branch_if_float64_is_nan(
            this as *mut CodeStubAssembler,
            TypedCodeAssemblerVariable::<Float64T>::value(search_num),
            nan_handling,
            not_nan_case,
        );
        bind!(this, not_nan_case);
        // Use unique_int32_constant instead of BoolConstant here in order to ensure
        // that the graph structure does not depend on the value of the predicate
        // (BoolConstant uses cached nodes).
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node_int32_t(CodeAssembler::unique_int32_constant(
                &raw mut (*this).base.base_code_assembler,
                (*this).can_vectorize as i32,
            )),
            not_nan_loop,
            GotoHint::None,
        );
        {
            rt::object!(
                simd_call = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::uint_ptr_less_than(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(array_length_untagged),
                    TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                        &raw mut (*this).base.base_code_assembler,
                        (*this).simd_threshold as isize,
                    )),
                )),
                not_nan_loop,
                simd_call,
                BranchHint::None,
            );
            bind!(this, simd_call);
            let simd_function = CodeAssembler::external_constant(
                &raw mut (*this).base.base_code_assembler,
                ExternalReference::array_indexof_includes_double(),
            );
            let result = CodeAssembler::unchecked_cast::<IntPtrT>(
                &raw mut (*this).base.base_code_assembler,
                CodeAssembler::call_c_function_machine_type_pair_machine_type_optional::<
                    FixedDoubleArray,
                    IntPtrT,
                    IntPtrT,
                    Object,
                >(
                    &raw mut (*this).base.base_code_assembler,
                    simd_function.to_node_ptr(),
                    optional::<MachineType>::from_v(MachineType::UintPtr()),
                    make_pair::<MachineType, TNode<FixedDoubleArray>>(MachineType::TaggedPointer(), elements),
                    make_pair::<MachineType, TNode<IntPtrT>>(MachineType::UintPtr(), array_length_untagged),
                    make_pair::<MachineType, TNode<IntPtrT>>(
                        MachineType::UintPtr(),
                        TypedCodeAssemblerVariable::<IntPtrT>::value(index_var),
                    ),
                    make_pair::<MachineType, TNode<Object>>(MachineType::TaggedPointer(), search_element),
                ),
            );
            TypedCodeAssemblerVariable::<IntPtrT>::assign(
                index_var,
                CodeAssembler::reinterpret_cast::<IntPtrT>(
                    &raw mut (*this).base.base_code_assembler,
                    result.to_node_ptr(),
                ),
            );
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_less_than(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(index_var)),
                    TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                        &raw mut (*this).base.base_code_assembler,
                        0,
                    )),
                )),
                return_not_found,
                return_found,
                BranchHint::None,
            );
        }
        bind!(this, not_nan_loop);
        {
            rt::object!(
                continue_loop = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::uint_ptr_less_than(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(index_var)),
                    TNode::<WordT>::from_t_node_int_ptr_t(array_length_untagged),
                )),
                return_not_found,
                GotoHint::None,
            );
            let element_k = CodeStubAssembler::load_fixed_double_array_element(
                this as *mut CodeStubAssembler,
                elements,
                TypedCodeAssemblerVariable::<IntPtrT>::value(index_var),
                std::ptr::null_mut::<CodeAssemblerLabel>(),
                std::ptr::null_mut::<CodeAssemblerLabel>(),
                MachineType::Float64(),
            );
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::float64_equal(
                    &raw mut (*this).base.base_code_assembler,
                    element_k,
                    TypedCodeAssemblerVariable::<Float64T>::value(search_num),
                )),
                return_found,
                continue_loop,
                BranchHint::None,
            );
            bind!(this, continue_loop);
            CodeStubAssembler::increment::<IntPtrT>(this as *mut CodeStubAssembler, index_var, 1);
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, not_nan_loop);
        }
        // Array.p.includes uses same_value_zero comparisons, where NaN == NaN.
        if matches!(variant, SearchVariant::Includes) {
            bind!(this, nan_loop);
            rt::object!(
                continue_loop = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::uint_ptr_less_than(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(index_var)),
                    TNode::<WordT>::from_t_node_int_ptr_t(array_length_untagged),
                )),
                return_not_found,
                GotoHint::None,
            );
            let element_k = CodeStubAssembler::load_fixed_double_array_element(
                this as *mut CodeStubAssembler,
                elements,
                TypedCodeAssemblerVariable::<IntPtrT>::value(index_var),
                std::ptr::null_mut::<CodeAssemblerLabel>(),
                std::ptr::null_mut::<CodeAssemblerLabel>(),
                MachineType::Float64(),
            );
            CodeStubAssembler::branch_if_float64_is_nan(
                this as *mut CodeStubAssembler,
                element_k,
                return_found,
                continue_loop,
            );
            bind!(this, continue_loop);
            CodeStubAssembler::increment::<IntPtrT>(this as *mut CodeStubAssembler, index_var, 1);
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, nan_loop);
        }
        bind!(this, return_found);
        if matches!(variant, SearchVariant::Includes) {
            CodeAssembler::return_(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Object>::from_t_node_true_read_only(CodeStubAssembler::true_constant(
                    this as *mut CodeStubAssembler,
                )),
            );
        } else {
            CodeAssembler::return_(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Object>::from_t_node_smi(CodeStubAssembler::smi_tag(
                    this as *mut CodeStubAssembler,
                    TypedCodeAssemblerVariable::<IntPtrT>::value(index_var),
                )),
            );
        }
        bind!(this, return_not_found);
        if matches!(variant, SearchVariant::Includes) {
            CodeAssembler::return_(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Object>::from_t_node_false_read_only(CodeStubAssembler::false_constant(
                    this as *mut CodeStubAssembler,
                )),
            );
        } else {
            CodeAssembler::return_(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Object>::from_t_node_number(CodeAssembler::number_constant(
                    &raw mut (*this).base.base_code_assembler,
                    -1.0,
                )),
            );
        }
    }

    pub unsafe fn generate_holey_doubles(
        this: *mut Self,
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
            >(
                CodeStubAssembler::smi_untag(this as *mut CodeStubAssembler, from_index),
                &raw mut (*this).base.base_code_assembler
            )
        );
        let array_length_untagged = CodeStubAssembler::positive_smi_untag(this as *mut CodeStubAssembler, array_length);
        rt::object!(
            nan_loop = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*this).base.base_code_assembler,
                index_var as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            not_nan_case = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            not_nan_loop = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*this).base.base_code_assembler,
                index_var as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            hole_loop = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*this).base.base_code_assembler,
                index_var as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            search_notnan = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            return_found = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            return_not_found = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<Float64T>,
            search_num = TypedCodeAssemblerVariable::<Float64T>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_FLOAT64_T as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        TypedCodeAssemblerVariable::<Float64T>::assign(
            search_num,
            CodeAssembler::float64_constant(&raw mut (*this).base.base_code_assembler, 0.0),
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                this as *mut CodeStubAssembler,
                TNode::<MaybeObject>::from_t_node_object(search_element),
            )),
            search_notnan,
            GotoHint::None,
        );
        TypedCodeAssemblerVariable::<Float64T>::assign(
            search_num,
            CodeStubAssembler::smi_to_float64(
                this as *mut CodeStubAssembler,
                <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                    &raw mut (*this).base.base_code_assembler,
                    search_element,
                    rt::EMPTY.as_ptr(),
                )),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, not_nan_case);
        bind!(this, search_notnan);
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_undefined(
                this as *mut CodeStubAssembler,
                search_element,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1670_VALUE.p() }),
            )),
            hole_loop,
            GotoHint::None,
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(TorqueGeneratedExportedMacrosAssembler::IsHeapNumber(
                &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                cast_2!(this, search_element),
            )),
            return_not_found,
            GotoHint::None,
        );
        TypedCodeAssemblerVariable::<Float64T>::assign(
            search_num,
            CodeStubAssembler::load_heap_number_value(this as *mut CodeStubAssembler, cast_2!(this, search_element)),
        );
        let nan_handling: *mut CodeAssemblerLabel =
            if matches!(variant, SearchVariant::Includes) { nan_loop } else { return_not_found };
        CodeStubAssembler::branch_if_float64_is_nan(
            this as *mut CodeStubAssembler,
            TypedCodeAssemblerVariable::<Float64T>::value(search_num),
            nan_handling,
            not_nan_case,
        );
        bind!(this, not_nan_case);
        // Use unique_int32_constant instead of BoolConstant here in order to ensure
        // that the graph structure does not depend on the value of the predicate
        // (BoolConstant uses cached nodes).
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node_int32_t(CodeAssembler::unique_int32_constant(
                &raw mut (*this).base.base_code_assembler,
                (*this).can_vectorize as i32,
            )),
            not_nan_loop,
            GotoHint::None,
        );
        {
            rt::object!(
                simd_call = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::uint_ptr_less_than(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(array_length_untagged),
                    TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                        &raw mut (*this).base.base_code_assembler,
                        (*this).simd_threshold as isize,
                    )),
                )),
                not_nan_loop,
                simd_call,
                BranchHint::None,
            );
            bind!(this, simd_call);
            let simd_function = CodeAssembler::external_constant(
                &raw mut (*this).base.base_code_assembler,
                ExternalReference::array_indexof_includes_double(),
            );
            let result = CodeAssembler::unchecked_cast::<IntPtrT>(
                &raw mut (*this).base.base_code_assembler,
                CodeAssembler::call_c_function_machine_type_pair_machine_type_optional::<
                    FixedDoubleArray,
                    IntPtrT,
                    IntPtrT,
                    Object,
                >(
                    &raw mut (*this).base.base_code_assembler,
                    simd_function.to_node_ptr(),
                    optional::<MachineType>::from_v(MachineType::UintPtr()),
                    make_pair::<MachineType, TNode<FixedDoubleArray>>(MachineType::TaggedPointer(), elements),
                    make_pair::<MachineType, TNode<IntPtrT>>(MachineType::UintPtr(), array_length_untagged),
                    make_pair::<MachineType, TNode<IntPtrT>>(
                        MachineType::UintPtr(),
                        TypedCodeAssemblerVariable::<IntPtrT>::value(index_var),
                    ),
                    make_pair::<MachineType, TNode<Object>>(MachineType::TaggedPointer(), search_element),
                ),
            );
            TypedCodeAssemblerVariable::<IntPtrT>::assign(
                index_var,
                CodeAssembler::reinterpret_cast::<IntPtrT>(
                    &raw mut (*this).base.base_code_assembler,
                    result.to_node_ptr(),
                ),
            );
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_less_than(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(index_var)),
                    TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                        &raw mut (*this).base.base_code_assembler,
                        0,
                    )),
                )),
                return_not_found,
                return_found,
                BranchHint::None,
            );
        }
        bind!(this, not_nan_loop);
        {
            rt::object!(
                continue_loop = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::uint_ptr_less_than(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(index_var)),
                    TNode::<WordT>::from_t_node_int_ptr_t(array_length_untagged),
                )),
                return_not_found,
                GotoHint::None,
            );
            // No need for hole checking here; the following Float64Equal will
            // return 'not equal' for holes anyway.
            let element_k = CodeStubAssembler::load_fixed_double_array_element(
                this as *mut CodeStubAssembler,
                elements,
                TypedCodeAssemblerVariable::<IntPtrT>::value(index_var),
                std::ptr::null_mut::<CodeAssemblerLabel>(),
                std::ptr::null_mut::<CodeAssemblerLabel>(),
                MachineType::Float64(),
            );
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::float64_equal(
                    &raw mut (*this).base.base_code_assembler,
                    element_k,
                    TypedCodeAssemblerVariable::<Float64T>::value(search_num),
                )),
                return_found,
                continue_loop,
                BranchHint::None,
            );
            bind!(this, continue_loop);
            CodeStubAssembler::increment::<IntPtrT>(this as *mut CodeStubAssembler, index_var, 1);
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, not_nan_loop);
        }
        // Array.p.includes uses same_value_zero comparisons, where NaN == NaN.
        if matches!(variant, SearchVariant::Includes) {
            bind!(this, nan_loop);
            rt::object!(
                continue_loop = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::uint_ptr_less_than(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(index_var)),
                    TNode::<WordT>::from_t_node_int_ptr_t(array_length_untagged),
                )),
                return_not_found,
                GotoHint::None,
            );
            // Load double value or continue if it's the hole NaN.
            let element_k = CodeStubAssembler::load_fixed_double_array_element(
                this as *mut CodeStubAssembler,
                elements,
                TypedCodeAssemblerVariable::<IntPtrT>::value(index_var),
                continue_loop,
                continue_loop,
                MachineType::Float64(),
            );
            CodeStubAssembler::branch_if_float64_is_nan(
                this as *mut CodeStubAssembler,
                element_k,
                return_found,
                continue_loop,
            );
            bind!(this, continue_loop);
            CodeStubAssembler::increment::<IntPtrT>(this as *mut CodeStubAssembler, index_var, 1);
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, nan_loop);
        }
        // Array.p.includes treats the hole as undefined.
        bind!(this, hole_loop);
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::uint_ptr_less_than(
                &raw mut (*this).base.base_code_assembler,
                TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(index_var)),
                TNode::<WordT>::from_t_node_int_ptr_t(array_length_untagged),
            )),
            return_not_found,
            GotoHint::None,
        );
        // Try to find undefined. If we find an explicit double encoded undefined,
        // go to `return_found`. For double holes, go to `return_found` only if we
        // check for existance of undefined. When computing the index, holes are
        // ignored (we don't pass a label).
        CodeStubAssembler::load_fixed_double_array_element(
            this as *mut CodeStubAssembler,
            elements,
            TypedCodeAssemblerVariable::<IntPtrT>::value(index_var),
            return_found,
            if matches!(variant, SearchVariant::Includes) {
                return_found
            } else {
                std::ptr::null_mut::<CodeAssemblerLabel>()
            },
            MachineType::None_(),
        );
        CodeStubAssembler::increment::<IntPtrT>(this as *mut CodeStubAssembler, index_var, 1);
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, hole_loop);
        bind!(this, return_found);
        if matches!(variant, SearchVariant::Includes) {
            CodeAssembler::return_(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Object>::from_t_node_true_read_only(CodeStubAssembler::true_constant(
                    this as *mut CodeStubAssembler,
                )),
            );
        } else {
            CodeAssembler::return_(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Object>::from_t_node_smi(CodeStubAssembler::smi_tag(
                    this as *mut CodeStubAssembler,
                    TypedCodeAssemblerVariable::<IntPtrT>::value(index_var),
                )),
            );
        }
        bind!(this, return_not_found);
        if matches!(variant, SearchVariant::Includes) {
            CodeAssembler::return_(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Object>::from_t_node_false_read_only(CodeStubAssembler::false_constant(
                    this as *mut CodeStubAssembler,
                )),
            );
        } else {
            CodeAssembler::return_(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Object>::from_t_node_number(CodeAssembler::number_constant(
                    &raw mut (*this).base.base_code_assembler,
                    -1.0,
                )),
            );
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
impl ArrayIncludesAssembler {
    pub unsafe fn generate_array_includes_impl(this: *mut Self) {
        let argc = CodeAssembler::change_int32_to_int_ptr(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Word32T>::from_t_node_int32_t(Self::unchecked_parameter(
                this,
                BuiltinArrayIncludesInterfaceDescriptorParameterIndices_64::JSActualArgumentsCount,
            )),
        );
        let context = Self::parameter(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_64::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1786_VALUE.p() }),
        );
        ArrayIncludesIndexofAssembler::generate(
            this as *mut ArrayIncludesIndexofAssembler,
            SearchVariant::Includes,
            argc,
            context,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ArrayIncludesIndexofAssembler::destroy(this as *mut ArrayIncludesIndexofAssembler);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArrayIncludes(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-array.prototype.includes
        rt::object!(assembler = ArrayIncludesAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ArrayIncludes".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            1325,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::ArrayIncludes);
        ArrayIncludesAssembler::generate_array_includes_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
impl ArrayIncludesAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayIncludesIndexofAssembler::construct(this as *mut ArrayIncludesIndexofAssembler, state);
        // https://tc39.es/ecma262/#sec-array.prototype.includes
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArrayIncludesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayIncludesAssembler) { ArrayIncludesAssembler::destroy(this) }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayIncludesSmiAssembler {
    pub base: ArrayIncludesIndexofAssembler,
}

#[cfg(feature = "builtins")]
impl ArrayIncludesSmiAssembler {
    pub unsafe fn generate_array_includes_smi_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_2::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_992_VALUE.p() }),
        );
        let elements = Self::parameter::<FixedArray>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_2::Elements,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1690_VALUE.p() }),
        );
        let search_element = Self::parameter::<Object>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_2::SearchElement,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1622_VALUE.p() }),
        );
        let array_length = Self::parameter::<Smi>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_2::Length,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1250_VALUE.p() }),
        );
        let from_index = Self::parameter::<Smi>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_2::FromIndex,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_618_VALUE.p() }),
        );
        ArrayIncludesIndexofAssembler::generate_smi_or_object(
            this as *mut ArrayIncludesIndexofAssembler,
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
    pub unsafe fn destroy(this: *mut Self) {
        ArrayIncludesIndexofAssembler::destroy(this as *mut ArrayIncludesIndexofAssembler);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArrayIncludesSmi(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ArrayIncludesSmiAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ArrayIncludesSmi".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            1333,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::ArrayIncludesSmi);
        ArrayIncludesSmiAssembler::generate_array_includes_smi_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
impl ArrayIncludesSmiAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayIncludesIndexofAssembler::construct(this as *mut ArrayIncludesIndexofAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_2,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArrayIncludesSmiAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayIncludesSmiAssembler) { ArrayIncludesSmiAssembler::destroy(this) }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayIncludesSmiOrObjectAssembler {
    pub base: ArrayIncludesIndexofAssembler,
}

#[cfg(feature = "builtins")]
impl ArrayIncludesSmiOrObjectAssembler {
    pub unsafe fn generate_array_includes_smi_or_object_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_3::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_239_VALUE.p() }),
        );
        let elements = Self::parameter::<FixedArray>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_3::Elements,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_803_VALUE.p() }),
        );
        let search_element = Self::parameter::<Object>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_3::SearchElement,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_464_VALUE.p() }),
        );
        let array_length = Self::parameter::<Smi>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_3::Length,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_722_VALUE.p() }),
        );
        let from_index = Self::parameter::<Smi>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_3::FromIndex,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_686_VALUE.p() }),
        );
        ArrayIncludesIndexofAssembler::generate_smi_or_object(
            this as *mut ArrayIncludesIndexofAssembler,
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
    pub unsafe fn destroy(this: *mut Self) {
        ArrayIncludesIndexofAssembler::destroy(this as *mut ArrayIncludesIndexofAssembler);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArrayIncludesSmiOrObject(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ArrayIncludesSmiOrObjectAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ArrayIncludesSmiOrObject".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            1344,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::ArrayIncludesSmiOrObject);
        ArrayIncludesSmiOrObjectAssembler::generate_array_includes_smi_or_object_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
impl ArrayIncludesSmiOrObjectAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayIncludesIndexofAssembler::construct(this as *mut ArrayIncludesIndexofAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_3,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArrayIncludesSmiOrObjectAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayIncludesSmiOrObjectAssembler) { ArrayIncludesSmiOrObjectAssembler::destroy(this) }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayIncludesPackedDoublesAssembler {
    pub base: ArrayIncludesIndexofAssembler,
}

#[cfg(feature = "builtins")]
impl ArrayIncludesPackedDoublesAssembler {
    pub unsafe fn generate_array_includes_packed_doubles_impl(this: *mut Self) {
        let elements = Self::parameter::<FixedArrayBase>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_12::Elements,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1225_VALUE.p() }),
        );
        let search_element = Self::parameter::<Object>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_12::SearchElement,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1517_VALUE.p() }),
        );
        let array_length = Self::parameter::<Smi>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_12::Length,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_858_VALUE.p() }),
        );
        let from_index = Self::parameter::<Smi>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_12::FromIndex,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1593_VALUE.p() }),
        );
        ArrayIncludesIndexofAssembler::return_if_empty(
            this as *mut ArrayIncludesIndexofAssembler,
            array_length,
            TNode::<Object>::from_t_node_false_read_only(CodeStubAssembler::false_constant(&raw mut (*this).base.base)),
        );
        ArrayIncludesIndexofAssembler::generate_packed_doubles(
            this as *mut ArrayIncludesIndexofAssembler,
            SearchVariant::Includes,
            <CodeAssemblerCheckedNode<FixedArrayBase, true>>::to_fixed_double_array_t_node(
                &mut CodeAssembler::cast_t_node::<FixedArrayBase>(
                    &raw mut (*this).base.base.base_code_assembler,
                    elements,
                    rt::EMPTY.as_ptr(),
                ),
            ),
            search_element,
            array_length,
            from_index,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ArrayIncludesIndexofAssembler::destroy(this as *mut ArrayIncludesIndexofAssembler);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArrayIncludesPackedDoubles(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ArrayIncludesPackedDoublesAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ArrayIncludesPackedDoubles".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            1355,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::ArrayIncludesPackedDoubles);
        ArrayIncludesPackedDoublesAssembler::generate_array_includes_packed_doubles_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
impl ArrayIncludesPackedDoublesAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayIncludesIndexofAssembler::construct(this as *mut ArrayIncludesIndexofAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_12,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArrayIncludesPackedDoublesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayIncludesPackedDoublesAssembler) {
        ArrayIncludesPackedDoublesAssembler::destroy(this)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayIncludesHoleyDoublesAssembler {
    pub base: ArrayIncludesIndexofAssembler,
}

#[cfg(feature = "builtins")]
impl ArrayIncludesHoleyDoublesAssembler {
    pub unsafe fn generate_array_includes_holey_doubles_impl(this: *mut Self) {
        let elements = Self::parameter::<FixedArrayBase>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_11::Elements,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_534_VALUE.p() }),
        );
        let search_element = Self::parameter::<Object>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_11::SearchElement,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_844_VALUE.p() }),
        );
        let array_length = Self::parameter::<Smi>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_11::Length,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1289_VALUE.p() }),
        );
        let from_index = Self::parameter::<Smi>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_11::FromIndex,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_293_VALUE.p() }),
        );
        ArrayIncludesIndexofAssembler::return_if_empty(
            this as *mut ArrayIncludesIndexofAssembler,
            array_length,
            TNode::<Object>::from_t_node_false_read_only(CodeStubAssembler::false_constant(&raw mut (*this).base.base)),
        );
        ArrayIncludesIndexofAssembler::generate_holey_doubles(
            this as *mut ArrayIncludesIndexofAssembler,
            SearchVariant::Includes,
            <CodeAssemblerCheckedNode<FixedArrayBase, true>>::to_fixed_double_array_t_node(
                &mut CodeAssembler::cast_t_node::<FixedArrayBase>(
                    &raw mut (*this).base.base.base_code_assembler,
                    elements,
                    rt::EMPTY.as_ptr(),
                ),
            ),
            search_element,
            array_length,
            from_index,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ArrayIncludesIndexofAssembler::destroy(this as *mut ArrayIncludesIndexofAssembler);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArrayIncludesHoleyDoubles(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ArrayIncludesHoleyDoublesAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ArrayIncludesHoleyDoubles".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            1366,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::ArrayIncludesHoleyDoubles);
        ArrayIncludesHoleyDoublesAssembler::generate_array_includes_holey_doubles_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
impl ArrayIncludesHoleyDoublesAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayIncludesIndexofAssembler::construct(this as *mut ArrayIncludesIndexofAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_11,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArrayIncludesHoleyDoublesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayIncludesHoleyDoublesAssembler) {
        ArrayIncludesHoleyDoublesAssembler::destroy(this)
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
impl ArrayIndexOfAssembler {
    pub unsafe fn generate_array_index_of_impl(this: *mut Self) {
        let argc = CodeAssembler::change_int32_to_int_ptr(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Word32T>::from_t_node_int32_t(Self::unchecked_parameter(
                this,
                BuiltinArrayIncludesInterfaceDescriptorParameterIndices_65::JSActualArgumentsCount,
            )),
        );
        let context = Self::parameter(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_65::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_669_VALUE.p() }),
        );
        ArrayIncludesIndexofAssembler::generate(
            this as *mut ArrayIncludesIndexofAssembler,
            SearchVariant::IndexOf,
            argc,
            context,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ArrayIncludesIndexofAssembler::destroy(this as *mut ArrayIncludesIndexofAssembler);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArrayIndexOf(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-array.prototype.indexof
        rt::object!(assembler = ArrayIndexOfAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ArrayIndexOf".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            1378,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::ArrayIndexOf);
        ArrayIndexOfAssembler::generate_array_index_of_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
impl ArrayIndexOfAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayIncludesIndexofAssembler::construct(this as *mut ArrayIncludesIndexofAssembler, state);
        // https://tc39.es/ecma262/#sec-array.prototype.indexof
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArrayIndexOfAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayIndexOfAssembler) { ArrayIndexOfAssembler::destroy(this) }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayIndexOfSmiAssembler {
    pub base: ArrayIncludesIndexofAssembler,
}

#[cfg(feature = "builtins")]
impl ArrayIndexOfSmiAssembler {
    pub unsafe fn generate_array_index_of_smi_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_4::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_182_VALUE.p() }),
        );
        let elements = Self::parameter::<FixedArray>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_4::Elements,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1223_VALUE.p() }),
        );
        let search_element = Self::parameter::<Object>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_4::SearchElement,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_692_VALUE.p() }),
        );
        let array_length = Self::parameter::<Smi>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_4::Length,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_729_VALUE.p() }),
        );
        let from_index = Self::parameter::<Smi>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_4::FromIndex,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1920_VALUE.p() }),
        );
        ArrayIncludesIndexofAssembler::generate_smi_or_object(
            this as *mut ArrayIncludesIndexofAssembler,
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
    pub unsafe fn destroy(this: *mut Self) {
        ArrayIncludesIndexofAssembler::destroy(this as *mut ArrayIncludesIndexofAssembler);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArrayIndexOfSmi(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ArrayIndexOfSmiAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ArrayIndexOfSmi".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            1386,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::ArrayIndexOfSmi);
        ArrayIndexOfSmiAssembler::generate_array_index_of_smi_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
impl ArrayIndexOfSmiAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayIncludesIndexofAssembler::construct(this as *mut ArrayIncludesIndexofAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_4,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArrayIndexOfSmiAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayIndexOfSmiAssembler) { ArrayIndexOfSmiAssembler::destroy(this) }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayIndexOfSmiOrObjectAssembler {
    pub base: ArrayIncludesIndexofAssembler,
}

#[cfg(feature = "builtins")]
impl ArrayIndexOfSmiOrObjectAssembler {
    pub unsafe fn generate_array_index_of_smi_or_object_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_5::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_356_VALUE.p() }),
        );
        let elements = Self::parameter::<FixedArray>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_5::Elements,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_483_VALUE.p() }),
        );
        let search_element = Self::parameter::<Object>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_5::SearchElement,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1116_VALUE.p() }),
        );
        let array_length = Self::parameter::<Smi>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_5::Length,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_404_VALUE.p() }),
        );
        let from_index = Self::parameter::<Smi>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_5::FromIndex,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_507_VALUE.p() }),
        );
        ArrayIncludesIndexofAssembler::generate_smi_or_object(
            this as *mut ArrayIncludesIndexofAssembler,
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
    pub unsafe fn destroy(this: *mut Self) {
        ArrayIncludesIndexofAssembler::destroy(this as *mut ArrayIncludesIndexofAssembler);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArrayIndexOfSmiOrObject(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ArrayIndexOfSmiOrObjectAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ArrayIndexOfSmiOrObject".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            1397,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::ArrayIndexOfSmiOrObject);
        ArrayIndexOfSmiOrObjectAssembler::generate_array_index_of_smi_or_object_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
impl ArrayIndexOfSmiOrObjectAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayIncludesIndexofAssembler::construct(this as *mut ArrayIncludesIndexofAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_5,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArrayIndexOfSmiOrObjectAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayIndexOfSmiOrObjectAssembler) { ArrayIndexOfSmiOrObjectAssembler::destroy(this) }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayIndexOfPackedDoublesAssembler {
    pub base: ArrayIncludesIndexofAssembler,
}

#[cfg(feature = "builtins")]
impl ArrayIndexOfPackedDoublesAssembler {
    pub unsafe fn generate_array_index_of_packed_doubles_impl(this: *mut Self) {
        let elements = Self::parameter::<FixedArrayBase>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_14::Elements,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1027_VALUE.p() }),
        );
        let search_element = Self::parameter::<Object>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_14::SearchElement,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_716_VALUE.p() }),
        );
        let array_length = Self::parameter::<Smi>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_14::Length,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1023_VALUE.p() }),
        );
        let from_index = Self::parameter::<Smi>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_14::FromIndex,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1606_VALUE.p() }),
        );
        ArrayIncludesIndexofAssembler::return_if_empty(
            this as *mut ArrayIncludesIndexofAssembler,
            array_length,
            TNode::<Object>::from_t_node_number(CodeAssembler::number_constant(
                &raw mut (*this).base.base.base_code_assembler,
                -1.0,
            )),
        );
        ArrayIncludesIndexofAssembler::generate_packed_doubles(
            this as *mut ArrayIncludesIndexofAssembler,
            SearchVariant::IndexOf,
            <CodeAssemblerCheckedNode<FixedArrayBase, true>>::to_fixed_double_array_t_node(
                &mut CodeAssembler::cast_t_node::<FixedArrayBase>(
                    &raw mut (*this).base.base.base_code_assembler,
                    elements,
                    rt::EMPTY.as_ptr(),
                ),
            ),
            search_element,
            array_length,
            from_index,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ArrayIncludesIndexofAssembler::destroy(this as *mut ArrayIncludesIndexofAssembler);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArrayIndexOfPackedDoubles(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ArrayIndexOfPackedDoublesAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ArrayIndexOfPackedDoubles".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            1408,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::ArrayIndexOfPackedDoubles);
        ArrayIndexOfPackedDoublesAssembler::generate_array_index_of_packed_doubles_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
impl ArrayIndexOfPackedDoublesAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayIncludesIndexofAssembler::construct(this as *mut ArrayIncludesIndexofAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_14,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArrayIndexOfPackedDoublesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayIndexOfPackedDoublesAssembler) {
        ArrayIndexOfPackedDoublesAssembler::destroy(this)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayIndexOfHoleyDoublesAssembler {
    pub base: ArrayIncludesIndexofAssembler,
}

#[cfg(feature = "builtins")]
impl ArrayIndexOfHoleyDoublesAssembler {
    pub unsafe fn generate_array_index_of_holey_doubles_impl(this: *mut Self) {
        let elements = Self::parameter::<FixedArrayBase>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_13::Elements,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1747_VALUE.p() }),
        );
        let search_element = Self::parameter::<Object>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_13::SearchElement,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_562_VALUE.p() }),
        );
        let array_length = Self::parameter::<Smi>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_13::Length,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1735_VALUE.p() }),
        );
        let from_index = Self::parameter::<Smi>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_13::FromIndex,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_545_VALUE.p() }),
        );
        ArrayIncludesIndexofAssembler::return_if_empty(
            this as *mut ArrayIncludesIndexofAssembler,
            array_length,
            TNode::<Object>::from_t_node_number(CodeAssembler::number_constant(
                &raw mut (*this).base.base.base_code_assembler,
                -1.0,
            )),
        );
        ArrayIncludesIndexofAssembler::generate_holey_doubles(
            this as *mut ArrayIncludesIndexofAssembler,
            SearchVariant::IndexOf,
            <CodeAssemblerCheckedNode<FixedArrayBase, true>>::to_fixed_double_array_t_node(
                &mut CodeAssembler::cast_t_node::<FixedArrayBase>(
                    &raw mut (*this).base.base.base_code_assembler,
                    elements,
                    rt::EMPTY.as_ptr(),
                ),
            ),
            search_element,
            array_length,
            from_index,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ArrayIncludesIndexofAssembler::destroy(this as *mut ArrayIncludesIndexofAssembler);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArrayIndexOfHoleyDoubles(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ArrayIndexOfHoleyDoublesAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ArrayIndexOfHoleyDoubles".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            1419,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::ArrayIndexOfHoleyDoubles);
        ArrayIndexOfHoleyDoublesAssembler::generate_array_index_of_holey_doubles_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
impl ArrayIndexOfHoleyDoublesAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayIncludesIndexofAssembler::construct(this as *mut ArrayIncludesIndexofAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_13,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArrayIndexOfHoleyDoublesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayIndexOfHoleyDoublesAssembler) { ArrayIndexOfHoleyDoublesAssembler::destroy(this) }
}

/// https://tc39.es/ecma262/#sec-array.prototype.values
#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayPrototypeValuesAssembler {
    pub base: CodeStubAssembler,
}

#[cfg(feature = "builtins")]
impl ArrayPrototypeValuesAssembler {
    pub unsafe fn generate_array_prototype_values_impl(this: *mut Self) {
        let context = Self::parameter::<NativeContext>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_71::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1062_VALUE.p() }),
        );
        let receiver = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_71::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1706_VALUE.p() }),
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_js_array_iterator(
                TorqueGeneratedExportedMacrosAssembler::CreateArrayIterator_2(
                    &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                    context,
                    CodeStubAssembler::to_object_inline(
                        this as *mut CodeStubAssembler,
                        TNode::<Context>::from_t_node_native_context(context),
                        receiver,
                    ),
                    IterationKind::Values,
                ),
            ),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArrayPrototypeValues(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-array.prototype.values
        rt::object!(assembler = ArrayPrototypeValuesAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ArrayPrototypeValues".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            1431,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::ArrayPrototypeValues);
        ArrayPrototypeValuesAssembler::generate_array_prototype_values_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
impl ArrayPrototypeValuesAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
        // https://tc39.es/ecma262/#sec-array.prototype.values
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_71,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/ecma262/#sec-array.prototype.values
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArrayPrototypeValuesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayPrototypeValuesAssembler) { ArrayPrototypeValuesAssembler::destroy(this) }
}

/// https://tc39.es/ecma262/#sec-array.prototype.entries
#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayPrototypeEntriesAssembler {
    pub base: CodeStubAssembler,
}

#[cfg(feature = "builtins")]
impl ArrayPrototypeEntriesAssembler {
    pub unsafe fn generate_array_prototype_entries_impl(this: *mut Self) {
        let context = Self::parameter::<NativeContext>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_67::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_107_VALUE.p() }),
        );
        let receiver = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_67::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_839_VALUE.p() }),
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_js_array_iterator(
                TorqueGeneratedExportedMacrosAssembler::CreateArrayIterator_2(
                    &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                    context,
                    CodeStubAssembler::to_object_inline(
                        this as *mut CodeStubAssembler,
                        TNode::<Context>::from_t_node_native_context(context),
                        receiver,
                    ),
                    IterationKind::Entries,
                ),
            ),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArrayPrototypeEntries(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-array.prototype.entries
        rt::object!(assembler = ArrayPrototypeEntriesAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ArrayPrototypeEntries".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            1439,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::ArrayPrototypeEntries);
        ArrayPrototypeEntriesAssembler::generate_array_prototype_entries_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
impl ArrayPrototypeEntriesAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
        // https://tc39.es/ecma262/#sec-array.prototype.entries
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_67,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/ecma262/#sec-array.prototype.entries
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArrayPrototypeEntriesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayPrototypeEntriesAssembler) { ArrayPrototypeEntriesAssembler::destroy(this) }
}

/// https://tc39.es/ecma262/#sec-array.prototype.keys
#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayPrototypeKeysAssembler {
    pub base: CodeStubAssembler,
}

#[cfg(feature = "builtins")]
impl ArrayPrototypeKeysAssembler {
    pub unsafe fn generate_array_prototype_keys_impl(this: *mut Self) {
        let context = Self::parameter::<NativeContext>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_68::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_466_VALUE.p() }),
        );
        let receiver = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_68::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_762_VALUE.p() }),
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_js_array_iterator(
                TorqueGeneratedExportedMacrosAssembler::CreateArrayIterator_2(
                    &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                    context,
                    CodeStubAssembler::to_object_inline(
                        this as *mut CodeStubAssembler,
                        TNode::<Context>::from_t_node_native_context(context),
                        receiver,
                    ),
                    IterationKind::Keys,
                ),
            ),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArrayPrototypeKeys(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-array.prototype.keys
        rt::object!(assembler = ArrayPrototypeKeysAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ArrayPrototypeKeys".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            1447,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::ArrayPrototypeKeys);
        ArrayPrototypeKeysAssembler::generate_array_prototype_keys_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
impl ArrayPrototypeKeysAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
        // https://tc39.es/ecma262/#sec-array.prototype.keys
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_68,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/ecma262/#sec-array.prototype.keys
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArrayPrototypeKeysAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayPrototypeKeysAssembler) { ArrayPrototypeKeysAssembler::destroy(this) }
}

/// https://tc39.es/ecma262/#sec-%arrayiteratorprototype%.next
#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayIteratorPrototypeNextAssembler {
    pub base: CodeStubAssembler,
}

#[cfg(feature = "builtins")]
impl ArrayIteratorPrototypeNextAssembler {
    pub unsafe fn generate_array_iterator_prototype_next_impl(this: *mut Self) {
        let method_name: *const i8 = c"Array Iterator.prototype.next".as_ptr();
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_66::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_19_VALUE.p() }),
        );
        let maybe_iterator = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_66::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1761_VALUE.p() }),
        );
        rt::object!(
            TypedCodeAssemblerVariable<Boolean>,
            var_done = TypedCodeAssemblerVariable::<Boolean>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_BOOLEAN as u8 },
            >(
                TNode::<Boolean>::from_t_node_true_read_only(CodeStubAssembler::true_constant(
                    this as *mut CodeStubAssembler
                )),
                &raw mut (*this).base.base_code_assembler
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_value = TypedCodeAssemblerVariable::<Object>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(
                TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                    this as *mut CodeStubAssembler
                )),
                &raw mut (*this).base.base_code_assembler
            )
        );
        rt::object!(
            allocate_entry_if_needed = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            allocate_iterator_result = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_typedarray = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_other = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            if_array = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_generic = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            set_done = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        // If O does not have all of the internal slots of an Array Iterator Instance
        // (22.1.5.3), throw a type_error exception
        CodeStubAssembler::throw_if_not_instance_type(
            this as *mut CodeStubAssembler,
            context,
            maybe_iterator,
            instance_types::JS_ARRAY_ITERATOR_TYPE,
            method_name,
        );
        let iterator =
            <CodeAssemblerCheckedNode<Object, true>>::to_js_array_iterator_t_node(&mut CodeAssembler::cast_t_node::<
                Object,
            >(
                &raw mut (*this).base.base_code_assembler,
                maybe_iterator,
                rt::EMPTY.as_ptr(),
            ));
        // Let a be O.[[IteratedObject]].
        let array = TorqueGeneratedExportedMacrosAssembler::LoadJSArrayIteratorIteratedObject(
            &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
            iterator,
        );
        // Let index be O.[[ArrayIteratorNextIndex]].
        let index = TorqueGeneratedExportedMacrosAssembler::LoadJSArrayIteratorNextIndex(
            &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
            iterator,
        );
        rt::object!(
            TypedCodeAssemblerVariable<Number>,
            var_max_length = TypedCodeAssemblerVariable::<Number>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_NUMBER as u8 },
            >(
                CodeAssembler::number_constant(&raw mut (*this).base.base_code_assembler, MAX_SAFE_INTEGER),
                &raw mut (*this).base.base_code_assembler
            )
        );
        // Dispatch based on the type of the {array}.
        let array_map = CodeStubAssembler::load_map(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_receiver(array),
        );
        let array_type = CodeStubAssembler::load_map_instance_type(this as *mut CodeStubAssembler, array_map);
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::instance_type_equal(
                this as *mut CodeStubAssembler,
                TNode::<Int32T>::from_t_node_uint16_t(array_type),
                instance_types::JS_ARRAY_TYPE as i32,
            )),
            if_array,
            GotoHint::None,
        );
        CodeStubAssembler::goto_if_number_greater_than_or_equal(
            this as *mut CodeStubAssembler,
            index,
            TypedCodeAssemblerVariable::<Number>::value(var_max_length),
            allocate_iterator_result,
        );
        // For performance we don't check against the detached instance type here, as
        // this is a very uncommon case. Instead it will be handled in if_oob.
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(
                CodeStubAssembler::is_js_typed_array_instance_type_maybe_false_if_detached(
                    this as *mut CodeStubAssembler,
                    TNode::<Int32T>::from_t_node_uint16_t(array_type),
                ),
            ),
            if_typedarray,
            if_other,
            BranchHint::None,
        );
        rt::object!(
            if_detached_typed_array = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        bind!(this, if_array);
        {
            // If {array} is a JSArray, then the {index} must be in Unsigned32 range.
            TypedCodeAssemblerVariable::<Number>::assign(
                var_max_length,
                CodeAssembler::number_constant(&raw mut (*this).base.base_code_assembler, MAX_UINT32 as f64),
            );
            // Check that the {index} is within range for the {array}. We handle all
            // kinds of JSArray's here, so we do the computation on Uint32.
            let index32 =
                CodeStubAssembler::change_non_negative_number_to_uint32(this as *mut CodeStubAssembler, index);
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::uint32_greater_than_or_equal(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint32_t(index32),
                    TNode::<Word32T>::from_t_node_uint32_t(CodeAssembler::uint32_constant(
                        &raw mut (*this).base.base_code_assembler,
                        MAX_UINT32,
                    )),
                )),
                allocate_iterator_result,
                GotoHint::None,
            );
            let length32 = CodeStubAssembler::change_non_negative_number_to_uint32(
                this as *mut CodeStubAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadJSArrayLength(
                    &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                    <CodeAssemblerCheckedNode<JSReceiver, true>>::to_js_array_t_node(
                        &mut CodeAssembler::cast_t_node::<JSReceiver>(
                            &raw mut (*this).base.base_code_assembler,
                            array,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                ),
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::uint32_less_than(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint32_t(index32),
                    TNode::<Word32T>::from_t_node_uint32_t(length32),
                )),
                set_done,
                GotoHint::None,
            );
            TorqueGeneratedExportedMacrosAssembler::StoreJSArrayIteratorNextIndex(
                &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                iterator,
                CodeStubAssembler::change_uint32_to_tagged(
                    this as *mut CodeStubAssembler,
                    CodeAssembler::uint32_add(
                        &raw mut (*this).base.base_code_assembler,
                        index32,
                        CodeAssembler::uint32_constant(&raw mut (*this).base.base_code_assembler, 1),
                    ),
                ),
            );
            TypedCodeAssemblerVariable::<Boolean>::assign(
                var_done,
                TNode::<Boolean>::from_t_node_false_read_only(CodeStubAssembler::false_constant(
                    this as *mut CodeStubAssembler,
                )),
            );
            TypedCodeAssemblerVariable::<Object>::assign(var_value, TNode::<Object>::from_t_node_number(index));
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_int32_t(CodeStubAssembler::load_and_untag_to_word32_object_field(
                        this as *mut CodeStubAssembler,
                        TNode::<HeapObject>::from_t_node_js_array_iterator(iterator),
                        offset_of!(JSArrayIterator, kind) as i32,
                    )),
                    TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                        &raw mut (*this).base.base_code_assembler,
                        IterationKind::Keys as i32,
                    )),
                )),
                allocate_iterator_result,
                GotoHint::None,
            );
            rt::object!(
                if_hole = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            let elements_kind = CodeStubAssembler::load_map_elements_kind(this as *mut CodeStubAssembler, array_map);
            let elements = CodeStubAssembler::load_elements(
                this as *mut CodeStubAssembler,
                <CodeAssemblerCheckedNode<JSReceiver, true>>::to_js_object_t_node(&mut CodeAssembler::cast_t_node::<
                    JSReceiver,
                >(
                    &raw mut (*this).base.base_code_assembler,
                    array,
                    rt::EMPTY.as_ptr(),
                )),
            );
            CodeStubAssembler::goto_if_force_slow_path(this as *mut CodeStubAssembler, if_generic);
            TypedCodeAssemblerVariable::<Object>::assign(
                var_value,
                CodeStubAssembler::load_fixed_array_base_element_as_tagged(
                    this as *mut CodeStubAssembler,
                    elements,
                    CodeAssembler::signed_word_t(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<WordT>::from_t_node_uint_ptr_t(CodeAssembler::change_uint32_to_word(
                            &raw mut (*this).base.base_code_assembler,
                            TNode::<Word32T>::from_t_node_uint32_t(index32),
                        )),
                    ),
                    elements_kind,
                    if_generic,
                    if_hole,
                ),
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, allocate_entry_if_needed);
            bind!(this, if_hole);
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_no_elements_protector_cell_invalid(
                    this as *mut CodeStubAssembler,
                )),
                if_generic,
                GotoHint::None,
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_prototype_initial_array_prototype(
                    this as *mut CodeStubAssembler,
                    context,
                    array_map,
                )),
                if_generic,
                GotoHint::None,
            );
            TypedCodeAssemblerVariable::<Object>::assign(
                var_value,
                TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                    this as *mut CodeStubAssembler,
                )),
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, allocate_entry_if_needed);
        }
        bind!(this, if_other);
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::instance_type_equal(
                this as *mut CodeStubAssembler,
                TNode::<Int32T>::from_t_node_uint16_t(array_type),
                instance_types::JS_DETACHED_TYPED_ARRAY_TYPE as i32,
            )),
            if_detached_typed_array,
            GotoHint::None,
        );
        // We cannot enter here with either JSArray's or JSTypedArray's.
        // Check that the {index} is within the bounds of the {array}s "length".
        let length =
            <CodeAssemblerCheckedNode<Object, true>>::to_number_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                CodeAssembler::call_builtin_object::<JSAny>(
                    &raw mut (*this).base.base_code_assembler,
                    builtin::ToLength,
                    TNode::<Object>::from_t_node_context(context),
                    CodeStubAssembler::get_property(
                        this as *mut CodeStubAssembler,
                        context,
                        TNode::<JSAny>::from_t_node_js_receiver(array),
                        Handle::<Name>::from_handle::<InternalizedString>(FactoryBase::<Factory>::length_string(
                            CodeAssembler::factory(&raw const (*this).base.base_code_assembler)
                                as *mut FactoryBase<Factory>,
                        )),
                    ),
                ),
                rt::EMPTY.as_ptr(),
            ));
        CodeStubAssembler::goto_if_number_greater_than_or_equal(
            this as *mut CodeStubAssembler,
            index,
            length,
            set_done,
        );
        // Detached typed array must have length 0.
        TorqueGeneratedExportedMacrosAssembler::StoreJSArrayIteratorNextIndex(
            &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
            iterator,
            CodeStubAssembler::number_inc(this as *mut CodeStubAssembler, index),
        );
        TypedCodeAssemblerVariable::<Boolean>::assign(
            var_done,
            TNode::<Boolean>::from_t_node_false_read_only(CodeStubAssembler::false_constant(
                this as *mut CodeStubAssembler,
            )),
        );
        TypedCodeAssemblerVariable::<Object>::assign(var_value, TNode::<Object>::from_t_node_number(index));
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_int32_t(CodeStubAssembler::load_and_untag_to_word32_object_field(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::from_t_node_js_array_iterator(iterator),
                    offset_of!(JSArrayIterator, kind) as i32,
                )),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    IterationKind::Keys as i32,
                )),
            )),
            allocate_iterator_result,
            if_generic,
            BranchHint::None,
        );
        bind!(this, set_done);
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
        TorqueGeneratedExportedMacrosAssembler::StoreJSArrayIteratorNextIndex(
            &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
            iterator,
            TypedCodeAssemblerVariable::<Number>::value(var_max_length),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, allocate_iterator_result);
        bind!(this, if_generic);
        TypedCodeAssemblerVariable::<Object>::assign(
            var_value,
            TNode::<Object>::from_t_node_js_any(CodeStubAssembler::get_property_object(
                this as *mut CodeStubAssembler,
                context,
                TNode::<JSAny>::from_t_node_js_receiver(array),
                TNode::<Object>::from_t_node_number(index),
            )),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, allocate_entry_if_needed);
        bind!(this, if_typedarray);
        // Overflowing uintptr range also means end of iteration.
        let index_uintptr = TorqueGeneratedExportedMacrosAssembler::ChangeSafeIntegerNumberToUintPtr(
            &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
            index,
            allocate_iterator_result,
        );
        // If we go outside of the {length}, we don't need to update the
        // [[ArrayIteratorNextIndex]] anymore, since a JSTypedArray's
        // length cannot change anymore, so this {iterator} will never
        // produce values again anyways.
        let length = CodeStubAssembler::load_js_typed_array_length_and_validate(
            this as *mut CodeStubAssembler,
            <CodeAssemblerCheckedNode<JSReceiver, true>>::to_js_typed_array_t_node(&mut CodeAssembler::cast_t_node::<
                JSReceiver,
            >(
                &raw mut (*this).base.base_code_assembler,
                array,
                rt::EMPTY.as_ptr(),
            )),
            TypedArrayAccessMode::Read,
            if_detached_typed_array,
            optional::<TNode<Int32T>>::from_nullopt_t(NULLOPT),
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::uint_ptr_less_than(
                &raw mut (*this).base.base_code_assembler,
                TNode::<WordT>::from_t_node_uint_ptr_t(index_uintptr),
                TNode::<WordT>::from_t_node_uint_ptr_t(length),
            )),
            set_done,
            GotoHint::None,
        );
        // TODO(v8:4153): Consider storing next index as uintptr. Update this and
        // the relevant TurboFan code.
        TorqueGeneratedExportedMacrosAssembler::StoreJSArrayIteratorNextIndex(
            &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
            iterator,
            CodeStubAssembler::change_uint_ptr_to_tagged(
                this as *mut CodeStubAssembler,
                CodeAssembler::uint_ptr_add(
                    &raw mut (*this).base.base_code_assembler,
                    index_uintptr,
                    CodeAssembler::uint_ptr_constant(&raw mut (*this).base.base_code_assembler, 1),
                ),
            ),
        );
        TypedCodeAssemblerVariable::<Boolean>::assign(
            var_done,
            TNode::<Boolean>::from_t_node_false_read_only(CodeStubAssembler::false_constant(
                this as *mut CodeStubAssembler,
            )),
        );
        TypedCodeAssemblerVariable::<Object>::assign(var_value, TNode::<Object>::from_t_node_number(index));
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_int32_t(CodeStubAssembler::load_and_untag_to_word32_object_field(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::from_t_node_js_array_iterator(iterator),
                    offset_of!(JSArrayIterator, kind) as i32,
                )),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    IterationKind::Keys as i32,
                )),
            )),
            allocate_iterator_result,
            GotoHint::None,
        );
        let elements_kind = CodeStubAssembler::load_map_elements_kind(this as *mut CodeStubAssembler, array_map);
        let data_ptr = CodeStubAssembler::load_js_typed_array_data_ptr(
            this as *mut CodeStubAssembler,
            <CodeAssemblerCheckedNode<JSReceiver, true>>::to_js_typed_array_t_node(&mut CodeAssembler::cast_t_node::<
                JSReceiver,
            >(
                &raw mut (*this).base.base_code_assembler,
                array,
                rt::EMPTY.as_ptr(),
            )),
        );
        TypedCodeAssemblerVariable::<Object>::assign(
            var_value,
            TNode::<Object>::from_t_node_numeric(CodeStubAssembler::load_fixed_typed_array_element_as_tagged_int32_t(
                this as *mut CodeStubAssembler,
                data_ptr,
                index_uintptr,
                elements_kind,
            )),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, allocate_entry_if_needed);
        bind!(this, if_detached_typed_array);
        CodeStubAssembler::throw_type_error(
            this as *mut CodeStubAssembler,
            context,
            MessageTemplate::TypedArrayValidateErrorOperation,
            method_name,
            std::ptr::null::<i8>(),
        );
        bind!(this, allocate_entry_if_needed);
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_int32_t(CodeStubAssembler::load_and_untag_to_word32_object_field(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::from_t_node_js_array_iterator(iterator),
                    offset_of!(JSArrayIterator, kind) as i32,
                )),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    IterationKind::Values as i32,
                )),
            )),
            allocate_iterator_result,
            GotoHint::None,
        );
        let result = CodeStubAssembler::allocate_js_iterator_result_for_entry(
            this as *mut CodeStubAssembler,
            context,
            TNode::<Object>::from_t_node_number(index),
            TypedCodeAssemblerVariable::<Object>::value(var_value),
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_js_object(result),
        );
        bind!(this, allocate_iterator_result);
        let result = CodeStubAssembler::allocate_js_iterator_result(
            this as *mut CodeStubAssembler,
            context,
            TypedCodeAssemblerVariable::<Object>::value(var_value),
            TypedCodeAssemblerVariable::<Boolean>::value(var_done),
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_js_object(result),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArrayIteratorPrototypeNext(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-%arrayiteratorprototype%.next
        rt::object!(assembler = ArrayIteratorPrototypeNextAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ArrayIteratorPrototypeNext".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            1455,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::ArrayIteratorPrototypeNext,
        );
        ArrayIteratorPrototypeNextAssembler::generate_array_iterator_prototype_next_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
impl ArrayIteratorPrototypeNextAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
        // https://tc39.es/ecma262/#sec-%arrayiteratorprototype%.next
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_66,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/ecma262/#sec-%arrayiteratorprototype%.next
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArrayIteratorPrototypeNextAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayIteratorPrototypeNextAssembler) {
        ArrayIteratorPrototypeNextAssembler::destroy(this)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayConstructorAssembler {
    pub base: ArrayBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl ArrayConstructorAssembler {
    pub unsafe fn generate_array_constructor_impl(this: *mut Self) {
        // This is a trampoline to ArrayConstructorImpl which just adds
        // allocation_site parameter value and sets new_target if necessary.
        let context = Self::parameter::<Context>(
            this,
            JSTrampolineDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1743_VALUE.p() }),
        );
        let function = Self::parameter::<JSFunction>(
            this,
            JSTrampolineDescriptorParameterIndices::Target,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1859_VALUE.p() }),
        );
        let mut new_target = Self::parameter::<Object>(
            this,
            JSTrampolineDescriptorParameterIndices::NewTarget,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_60_VALUE.p() }),
        );
        let argc = Self::unchecked_parameter(this, JSTrampolineDescriptorParameterIndices::ActualArgumentsCount);
        // If new_target is undefined, then this is the 'Call' case, so set new_target
        // to function.
        new_target = CodeStubAssembler::select_constant::<Object, { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
            this as *mut CodeStubAssembler,
            CodeStubAssembler::is_undefined(
                this as *mut CodeStubAssembler,
                new_target,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1781_VALUE.p() }),
            ),
            TNode::<Object>::from_t_node_js_function(function),
            new_target,
        );
        // Run the native code for the Array function called as a normal function.
        let no_gc_site = TNode::<Oddball>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
            this as *mut CodeStubAssembler,
        ));
        CodeAssembler::tail_call_builtin::<JSFunction, Object, Int32T, Oddball>(
            this as *mut CodeAssembler,
            builtin::ArrayConstructorImpl,
            TNode::<Object>::from_t_node_context(context),
            function,
            new_target,
            argc,
            no_gc_site,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ArrayBuiltinsAssembler::destroy(this as *mut ArrayBuiltinsAssembler); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArrayConstructor(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ArrayConstructorAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ArrayConstructor".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            1656,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::ArrayConstructor);
        ArrayConstructorAssembler::generate_array_constructor_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
impl ArrayConstructorAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayBuiltinsAssembler::construct(this as *mut ArrayBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: JSTrampolineDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(this as *mut CodeAssembler, index as i32, loc)
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArrayConstructorAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayConstructorAssembler) { ArrayConstructorAssembler::destroy(this) }
}

#[cfg(feature = "builtins")]
impl ArrayBuiltinsAssembler {
    pub unsafe fn tail_call_array_constructor_stub(
        this: *mut Self,
        callable: *const Callable,
        context: TNode<Context>,
        target: TNode<JSFunction>,
        allocation_site_or_undefined: TNode<HeapObject>,
        argc: TNode<Int32T>,
    ) {
        let code = CodeAssembler::heap_constant_no_hole::<Code>(this as *mut CodeAssembler, (*callable).code());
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
        CodeAssembler::tail_call_stub_call_interface_descriptor::<JSFunction, HeapObject, Int32T>(
            this as *mut CodeAssembler,
            &ArrayNArgumentsConstructorDescriptor::new().base.base,
            code,
            TNode::<Object>::from_t_node_context(context),
            target,
            allocation_site_or_undefined,
            argc,
        );
    }

    pub unsafe fn create_array_dispatch_no_argument(
        this: *mut Self,
        context: TNode<Context>,
        target: TNode<JSFunction>,
        argc: TNode<Int32T>,
        mode: AllocationSiteOverrideMode,
        mut allocation_site: optional<TNode<AllocationSite>>,
    ) {
        if matches!(mode, AllocationSiteOverrideMode::DISABLE_ALLOCATION_SITES) {
            let callable = CodeFactory::array_no_argument_constructor(
                CodeAssembler::isolate(this as *const CodeAssembler),
                get_initial_fast_elements_kind(),
                mode,
            );
            Self::tail_call_array_constructor_stub(
                this,
                &raw const callable,
                context,
                target,
                TNode::<HeapObject>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                    this as *mut CodeStubAssembler,
                )),
                argc,
            );
        } else {
            let elements_kind = CodeStubAssembler::load_elements_kind_allocation_site(
                this as *mut CodeStubAssembler,
                *optional::<TNode<AllocationSite>>::deref_mut(&raw mut allocation_site),
            );
            // TODO(ishell): Compute the builtin index dynamically instead of
            // iterating over all expected elements kinds.
            let last_index = get_sequence_index_from_fast_elements_kind(ElementsKind::TERMINAL_FAST_ELEMENTS_KIND);
            let mut i: i32 = 0;
            while i <= last_index {
                {
                    rt::object!(
                        next = CodeAssemblerLabel::construct(
                            this as *mut CodeAssembler,
                            CodeAssemblerLabelType::NonDeferred
                        )
                    );
                    let kind = get_fast_elements_kind_from_sequence_index(i);
                    CodeAssembler::goto_if_not(
                        this as *mut CodeAssembler,
                        TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                            this as *mut CodeAssembler,
                            TNode::<Word32T>::from_t_node_int32_t(elements_kind),
                            TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                                this as *mut CodeAssembler,
                                kind as i32,
                            )),
                        )),
                        next,
                        GotoHint::None,
                    );
                    let callable = CodeFactory::array_no_argument_constructor(
                        CodeAssembler::isolate(this as *const CodeAssembler),
                        kind,
                        mode,
                    );
                    Self::tail_call_array_constructor_stub(
                        this,
                        &raw const callable,
                        context,
                        target,
                        TNode::<HeapObject>::from_t_node_allocation_site(
                            *optional::<TNode<AllocationSite>>::deref_mut(&raw mut allocation_site),
                        ),
                        argc,
                    );
                    bind!(this, next);
                }
                i = i.wrapping_add(1);
            }
            // If we reached this point there is a problem.
            CodeStubAssembler::abort(
                this as *mut CodeStubAssembler,
                AbortReason::UnexpectedElementsKindInArrayConstructor,
            );
        }
    }

    pub unsafe fn create_array_dispatch_single_argument(
        this: *mut Self,
        context: TNode<Context>,
        target: TNode<JSFunction>,
        argc: TNode<Int32T>,
        mode: AllocationSiteOverrideMode,
        mut allocation_site: optional<TNode<AllocationSite>>,
    ) {
        if matches!(mode, AllocationSiteOverrideMode::DISABLE_ALLOCATION_SITES) {
            let initial = get_initial_fast_elements_kind();
            let holey_initial = get_holey_elements_kind(initial);
            let callable = CodeFactory::array_single_argument_constructor(
                CodeAssembler::isolate(this as *const CodeAssembler),
                holey_initial,
                mode,
            );
            Self::tail_call_array_constructor_stub(
                this,
                &raw const callable,
                context,
                target,
                TNode::<HeapObject>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                    this as *mut CodeStubAssembler,
                )),
                argc,
            );
        } else {
            let transition_info = CodeStubAssembler::load_transition_info(
                this as *mut CodeStubAssembler,
                *optional::<TNode<AllocationSite>>::deref_mut(&raw mut allocation_site),
            );
            // Least significant bit in fast array elements kind means holeyness.
            const { assert!(ElementsKind::PACKED_SMI_ELEMENTS as i32 == 0) };
            const { assert!(ElementsKind::HOLEY_SMI_ELEMENTS as i32 == 1) };
            const { assert!(ElementsKind::PACKED_ELEMENTS as i32 == 2) };
            const { assert!(ElementsKind::HOLEY_ELEMENTS as i32 == 3) };
            const { assert!(ElementsKind::PACKED_DOUBLE_ELEMENTS as i32 == 4) };
            const { assert!(ElementsKind::HOLEY_DOUBLE_ELEMENTS as i32 == 5) };
            rt::object!(
                normal_sequence =
                    CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                TypedCodeAssemblerVariable<Int32T>,
                var_elements_kind = TypedCodeAssemblerVariable::<Int32T>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF as u8 },
                >(
                    CodeAssembler::signed(
                        this as *mut CodeAssembler,
                        TNode::<Word32T>::from_t_node_uint32_t(CodeStubAssembler::decode_word32::<
                            { BIT_FIELD_SHIFT_0 },
                            { <BitField<ElementsKind, 0, 6>>::MASK_ELEMENTS_KIND },
                        >(
                            this as *mut CodeStubAssembler,
                            TNode::<Word32T>::from_t_node_int32_t(CodeStubAssembler::smi_to_int32(
                                this as *mut CodeStubAssembler,
                                transition_info
                            ))
                        ))
                    ),
                    this as *mut CodeAssembler
                )
            );
            // Is the low bit set? If so, we are holey and that is good.
            let fast_elements_kind_holey_mask =
                <BitField<ElementsKind, 0, 6>>::encode::<{ BIT_FIELD_SHIFT_0 }>(ElementsKind::HOLEY_SMI_ELEMENTS)
                    as i32;
            CodeAssembler::goto_if(
                this as *mut CodeAssembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_set_smi(
                    this as *mut CodeStubAssembler,
                    transition_info,
                    fast_elements_kind_holey_mask,
                )),
                normal_sequence,
                GotoHint::None,
            );
            // Make elements kind holey and update elements kind in the type info.
            TypedCodeAssemblerVariable::<Int32T>::assign(
                var_elements_kind,
                CodeAssembler::word32_or(
                    this as *mut CodeAssembler,
                    TypedCodeAssemblerVariable::<Int32T>::value(var_elements_kind),
                    CodeAssembler::int32_constant(this as *mut CodeAssembler, 1),
                ),
            );
            CodeStubAssembler::store_object_field_no_write_barrier_i32::<
                Smi,
                { MachineRepresentationOf::<Smi>::VALUE as u8 },
            >(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_allocation_site(*optional::<TNode<AllocationSite>>::deref_mut(
                    &raw mut allocation_site,
                )),
                offset_of!(AllocationSite, transition_info_or_boilerplate) as i32,
                CodeStubAssembler::smi_or(
                    this as *mut CodeStubAssembler,
                    transition_info,
                    CodeAssembler::smi_constant_i32(this as *mut CodeAssembler, fast_elements_kind_holey_mask),
                ),
            );
            CodeAssembler::goto(this as *mut CodeAssembler, normal_sequence);
            bind!(this, normal_sequence);
            // TODO(ishell): Compute the builtin index dynamically instead of
            // iterating over all expected elements kinds.
            // TODO(ishell): Given that the code above ensures that the elements kind
            // is holey we can skip checking with non-holey elements kinds.
            let last_index = get_sequence_index_from_fast_elements_kind(ElementsKind::TERMINAL_FAST_ELEMENTS_KIND);
            let mut i: i32 = 0;
            while i <= last_index {
                {
                    rt::object!(
                        next = CodeAssemblerLabel::construct(
                            this as *mut CodeAssembler,
                            CodeAssemblerLabelType::NonDeferred
                        )
                    );
                    let kind = get_fast_elements_kind_from_sequence_index(i);
                    CodeAssembler::goto_if_not(
                        this as *mut CodeAssembler,
                        TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                            this as *mut CodeAssembler,
                            TNode::<Word32T>::from_t_node_int32_t(TypedCodeAssemblerVariable::<Int32T>::value(
                                var_elements_kind,
                            )),
                            TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                                this as *mut CodeAssembler,
                                kind as i32,
                            )),
                        )),
                        next,
                        GotoHint::None,
                    );
                    let callable = CodeFactory::array_single_argument_constructor(
                        CodeAssembler::isolate(this as *const CodeAssembler),
                        kind,
                        mode,
                    );
                    Self::tail_call_array_constructor_stub(
                        this,
                        &raw const callable,
                        context,
                        target,
                        TNode::<HeapObject>::from_t_node_allocation_site(
                            *optional::<TNode<AllocationSite>>::deref_mut(&raw mut allocation_site),
                        ),
                        argc,
                    );
                    bind!(this, next);
                }
                i = i.wrapping_add(1);
            }
            // If we reached this point there is a problem.
            CodeStubAssembler::abort(
                this as *mut CodeStubAssembler,
                AbortReason::UnexpectedElementsKindInArrayConstructor,
            );
        }
    }

    pub unsafe fn generate_dispatch_to_array_stub(
        this: *mut Self,
        context: TNode<Context>,
        target: TNode<JSFunction>,
        argc: TNode<Int32T>,
        mode: AllocationSiteOverrideMode,
        allocation_site: optional<TNode<AllocationSite>>,
    ) {
        rt::local!(args = CodeStubArguments::construct_int32_t(this as *mut CodeStubAssembler, argc));
        rt::object!(
            check_one_case =
                CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            fallthrough =
                CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        CodeAssembler::goto_if_not(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_equal(
                this as *mut CodeAssembler,
                TNode::<WordT>::from_t_node_int_ptr_t(CodeStubArguments::get_length_without_receiver(args)),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, 0)),
            )),
            check_one_case,
            GotoHint::None,
        );
        Self::create_array_dispatch_no_argument(this, context, target, argc, mode, allocation_site);
        bind!(this, check_one_case);
        CodeAssembler::goto_if_not(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_equal(
                this as *mut CodeAssembler,
                TNode::<WordT>::from_t_node_int_ptr_t(CodeStubArguments::get_length_without_receiver(args)),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, 1)),
            )),
            fallthrough,
            GotoHint::None,
        );
        Self::create_array_dispatch_single_argument(this, context, target, argc, mode, allocation_site);
        bind!(this, fallthrough);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayConstructorImplAssembler {
    pub base: ArrayBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl ArrayConstructorImplAssembler {
    pub unsafe fn generate_array_constructor_impl_impl(this: *mut Self) {
        let target = Self::parameter::<JSFunction>(
            this,
            ArrayConstructorDescriptorParameterIndices::Target,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_890_VALUE.p() }),
        );
        let new_target = Self::parameter::<Object>(
            this,
            ArrayConstructorDescriptorParameterIndices::NewTarget,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1911_VALUE.p() }),
        );
        let argc = Self::unchecked_parameter(this, ArrayConstructorDescriptorParameterIndices::ActualArgumentsCount);
        let maybe_allocation_site = Self::parameter::<HeapObject>(
            this,
            ArrayConstructorDescriptorParameterIndices::AllocationSite,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1337_VALUE.p() }),
        );
        // Initial map for the builtin Array functions should be Map.
        // We should either have undefined or a valid AllocationSite
        // "Enter" the context of the Array function.
        let context =
            <CodeAssemblerCheckedNode<Object, true>>::to_context_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                this as *mut CodeAssembler,
                CodeStubAssembler::load_object_field(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::from_t_node_js_function(target),
                    offset_of!(JSFunction, context) as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        rt::object!(
            runtime = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::Deferred)
        );
        CodeAssembler::goto_if(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_not_equal(
                this as *mut CodeStubAssembler,
                TNode::<UnionHeapObject>::from_t_node_js_function(target),
                TNode::<UnionHeapObject>::from_t_node_object(new_target),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1229_VALUE.p() }),
            )),
            runtime,
            GotoHint::None,
        );
        rt::object!(
            no_info = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        // If the feedback vector is the undefined value call an array constructor
        // that doesn't use AllocationSites.
        CodeAssembler::goto_if(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_undefined(
                this as *mut CodeStubAssembler,
                TNode::<Object>::from_t_node_heap_object(maybe_allocation_site),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_870_VALUE.p() }),
            )),
            no_info,
            GotoHint::None,
        );
        ArrayBuiltinsAssembler::generate_dispatch_to_array_stub(
            this as *mut ArrayBuiltinsAssembler,
            context,
            target,
            argc,
            AllocationSiteOverrideMode::DONT_OVERRIDE,
            optional::<TNode<AllocationSite>>::from_v_heap_object(&mut CodeAssembler::cast_t_node::<HeapObject>(
                this as *mut CodeAssembler,
                maybe_allocation_site,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::goto(this as *mut CodeAssembler, runtime);
        bind!(this, no_info);
        ArrayBuiltinsAssembler::generate_dispatch_to_array_stub(
            this as *mut ArrayBuiltinsAssembler,
            context,
            target,
            argc,
            AllocationSiteOverrideMode::DISABLE_ALLOCATION_SITES,
            optional::<TNode<AllocationSite>>::from_nullopt_t(NULLOPT),
        );
        CodeAssembler::goto(this as *mut CodeAssembler, runtime);
        bind!(this, runtime);
        ArrayBuiltinsAssembler::generate_array_n_arguments_constructor(
            this as *mut ArrayBuiltinsAssembler,
            context,
            target,
            new_target,
            argc,
            maybe_allocation_site,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ArrayBuiltinsAssembler::destroy(this as *mut ArrayBuiltinsAssembler); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArrayConstructorImpl(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ArrayConstructorImplAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ArrayConstructorImpl".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            1826,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::ArrayConstructorImpl);
        ArrayConstructorImplAssembler::generate_array_constructor_impl_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
impl ArrayConstructorImplAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayBuiltinsAssembler::construct(this as *mut ArrayBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ArrayConstructorDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(this as *mut CodeAssembler, index as i32, loc)
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArrayConstructorImplAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayConstructorImplAssembler) { ArrayConstructorImplAssembler::destroy(this) }
}

#[cfg(feature = "builtins")]
impl ArrayBuiltinsAssembler {
    pub unsafe fn generate_constructor(
        this: *mut Self,
        context: TNode<Context>,
        array_function: TNode<JSAnyNotSmi>,
        array_map: TNode<Map>,
        array_size: TNode<Object>,
        allocation_site: TNode<HeapObject>,
        elements_kind: ElementsKind,
        mode: AllocationSiteMode,
    ) {
        rt::object!(
            ok = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            smi_size = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            small_smi_size =
                CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            call_runtime = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::Deferred)
        );
        CodeAssembler::branch_integral_t(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                this as *mut CodeStubAssembler,
                TNode::<MaybeObject>::from_t_node_object(array_size),
            )),
            smi_size,
            call_runtime,
            BranchHint::None,
        );
        bind!(this, smi_size);
        let array_size_smi = cast_3!(this, array_size);
        if CodeStubAssembler::is_fast_packed_elements_kind(this as *mut CodeStubAssembler, elements_kind) {
            rt::object!(
                abort = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::Deferred)
            );
            CodeAssembler::branch_integral_t(
                this as *mut CodeAssembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::smi_equal(
                    this as *mut CodeStubAssembler,
                    array_size_smi,
                    CodeAssembler::smi_constant_i32(this as *mut CodeAssembler, 0),
                )),
                small_smi_size,
                abort,
                BranchHint::None,
            );
            bind!(this, abort);
            let reason = CodeAssembler::smi_constant_abort_reason(
                this as *mut CodeAssembler,
                AbortReason::AllocatingNonEmptyPackedArray,
            );
            CodeAssembler::tail_call_runtime_object_function_id::<Smi>(
                this as *mut CodeAssembler,
                FunctionId::Abort,
                TNode::<Object>::from_t_node_context(context),
                reason,
            );
        } else {
            CodeAssembler::branch_integral_t(
                this as *mut CodeAssembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::smi_above_or_equal(
                    this as *mut CodeStubAssembler,
                    array_size_smi,
                    CodeAssembler::smi_constant_i32(
                        this as *mut CodeAssembler,
                        JSArray::INITIAL_MAX_FAST_ELEMENT_ARRAY,
                    ),
                )),
                call_runtime,
                small_smi_size,
                BranchHint::None,
            );
        }
        bind!(this, small_smi_size);
        let array: TNode<JSArray> = {
            let mut t = rt::room!(CodeAssemblerCheckedNode<HeapObject, true>);
            CodeStubAssembler::allocate_js_array_allocation_site(
                this as *mut CodeStubAssembler,
                elements_kind,
                array_map,
                array_size_smi,
                array_size_smi,
                if matches!(mode, AllocationSiteMode::DONT_TRACK_ALLOCATION_SITE) {
                    optional::<TNode<AllocationSite>>::from_nullopt_t(NULLOPT)
                } else {
                    t = CodeAssembler::cast_t_node::<HeapObject>(
                        this as *mut CodeAssembler,
                        allocation_site,
                        rt::EMPTY.as_ptr(),
                    );
                    optional::<TNode<AllocationSite>>::from_v_heap_object(&raw mut t)
                },
                <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
            )
        };
        CodeAssembler::return_(this as *mut CodeAssembler, TNode::<Object>::from_t_node_js_array(array));
        bind!(this, call_runtime);
        CodeStubAssembler::tail_call_runtime_new_array(
            this as *mut CodeStubAssembler,
            context,
            TNode::<JSAny>::from_t_node_js_any_not_smi(array_function),
            array_size,
            TNode::<Object>::from_t_node_js_any_not_smi(array_function),
            TNode::<Object>::from_t_node_heap_object(allocation_site),
        );
    }

    pub unsafe fn generate_array_no_argument_constructor(
        this: *mut Self,
        kind: ElementsKind,
        mode: AllocationSiteOverrideMode,
    ) {
        let native_context = CodeStubAssembler::load_object_field_as_native_context(
            this as *mut CodeStubAssembler,
            CodeAssembler::parameter_heap_object(
                this as *mut CodeAssembler,
                ArrayNoArgumentConstructorDescriptorParameterIndices::Function as i32,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1438_VALUE.p() }),
            ),
            offset_of!(JSFunction, context) as i32,
        );
        let track_allocation_site =
            AllocationSite::should_track(kind) && !matches!(mode, AllocationSiteOverrideMode::DISABLE_ALLOCATION_SITES);
        let allocation_site: optional<TNode<AllocationSite>> = if track_allocation_site {
            optional::<TNode<AllocationSite>>::from_v(CodeAssembler::parameter_allocation_site(
                this as *mut CodeAssembler,
                ArrayNoArgumentConstructorDescriptorParameterIndices::AllocationSite as i32,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_790_VALUE.p() }),
            ))
        } else {
            optional::<TNode<AllocationSite>>::from_nullopt_t(NULLOPT)
        };
        let array_map = CodeStubAssembler::load_js_array_elements_map_elements_kind(
            this as *mut CodeStubAssembler,
            kind,
            native_context,
        );
        let array = CodeStubAssembler::allocate_js_array_int_ptr_t_allocation_site(
            this as *mut CodeStubAssembler,
            kind,
            array_map,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, JSArray::PREALLOCATED_ARRAY_ELEMENTS as isize),
            CodeAssembler::smi_constant_i32(this as *mut CodeAssembler, 0),
            allocation_site,
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
        );
        CodeAssembler::return_(this as *mut CodeAssembler, TNode::<Object>::from_t_node_js_array(array));
    }

    pub unsafe fn generate_array_single_argument_constructor(
        this: *mut Self,
        kind: ElementsKind,
        mode: AllocationSiteOverrideMode,
    ) {
        let context = CodeAssembler::parameter_context(
            this as *mut CodeAssembler,
            ArraySingleArgumentConstructorDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_918_VALUE.p() }),
        );
        let function = CodeAssembler::parameter_js_any_not_smi(
            this as *mut CodeAssembler,
            ArraySingleArgumentConstructorDescriptorParameterIndices::Function as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_221_VALUE.p() }),
        );
        let native_context = <CodeAssemblerCheckedNode<Object, true>>::to_native_context_t_node(
            &mut CodeAssembler::cast_t_node::<Object>(
                this as *mut CodeAssembler,
                CodeStubAssembler::load_object_field(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::from_t_node_js_any_not_smi(function),
                    offset_of!(JSFunction, context) as i32,
                ),
                rt::EMPTY.as_ptr(),
            ),
        );
        let array_map = CodeStubAssembler::load_js_array_elements_map_elements_kind(
            this as *mut CodeStubAssembler,
            kind,
            native_context,
        );
        let mut allocation_site_mode = AllocationSiteMode::DONT_TRACK_ALLOCATION_SITE;
        if matches!(mode, AllocationSiteOverrideMode::DONT_OVERRIDE) {
            allocation_site_mode = if AllocationSite::should_track(kind) {
                AllocationSiteMode::TRACK_ALLOCATION_SITE
            } else {
                AllocationSiteMode::DONT_TRACK_ALLOCATION_SITE
            };
        }
        let array_size = CodeAssembler::parameter_object(
            this as *mut CodeAssembler,
            ArraySingleArgumentConstructorDescriptorParameterIndices::ArraySizeSmiParameter as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1035_VALUE.p() }),
        );
        // allocation_site can be Undefined or an AllocationSite
        let allocation_site = CodeAssembler::parameter_heap_object(
            this as *mut CodeAssembler,
            ArraySingleArgumentConstructorDescriptorParameterIndices::AllocationSite as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1796_VALUE.p() }),
        );
        Self::generate_constructor(
            this,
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
        this: *mut Self,
        context: TNode<Context>,
        target: TNode<JSFunction>,
        new_target: TNode<Object>,
        mut argc: TNode<Int32T>,
        maybe_allocation_site: TNode<HeapObject>,
    ) {
        // Replace incoming JS receiver argument with the target.
        // TODO(ishell): Avoid replacing the target on the stack and just add it
        // as another additional parameter for Runtime::NewArray.
        rt::local!(args = CodeStubArguments::construct_int32_t(this as *mut CodeStubAssembler, argc));
        CodeStubArguments::set_receiver(args, TNode::<JSAny>::from_t_node_js_function(target));
        // Adjust arguments count for the runtime call:
        // +2 for new_target and maybe_allocation_site.
        argc = CodeAssembler::int32_add(
            this as *mut CodeAssembler,
            CodeStubAssembler::truncate_int_ptr_to_int32(
                this as *mut CodeStubAssembler,
                CodeStubArguments::get_length_with_receiver(args),
            ),
            CodeAssembler::int32_constant(this as *mut CodeAssembler, 2),
        );
        CodeAssembler::tail_call_runtime_int32_t(
            this as *mut CodeAssembler,
            FunctionId::NewArray,
            argc,
            TNode::<Object>::from_t_node_context(context),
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
impl ArrayNArgumentsConstructorAssembler {
    pub unsafe fn generate_array_n_arguments_constructor_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            ArrayNArgumentsConstructorDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_255_VALUE.p() }),
        );
        let target = Self::parameter::<JSFunction>(
            this,
            ArrayNArgumentsConstructorDescriptorParameterIndices::Function,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_439_VALUE.p() }),
        );
        let argc =
            Self::unchecked_parameter(this, ArrayNArgumentsConstructorDescriptorParameterIndices::ActualArgumentsCount);
        let maybe_allocation_site = Self::parameter::<HeapObject>(
            this,
            ArrayNArgumentsConstructorDescriptorParameterIndices::AllocationSite,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_181_VALUE.p() }),
        );
        ArrayBuiltinsAssembler::generate_array_n_arguments_constructor(
            this as *mut ArrayBuiltinsAssembler,
            context,
            target,
            TNode::<Object>::from_t_node_js_function(target),
            argc,
            maybe_allocation_site,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ArrayBuiltinsAssembler::destroy(this as *mut ArrayBuiltinsAssembler); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArrayNArgumentsConstructor(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ArrayNArgumentsConstructorAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ArrayNArgumentsConstructor".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            1973,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::ArrayNArgumentsConstructor,
        );
        ArrayNArgumentsConstructorAssembler::generate_array_n_arguments_constructor_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
impl ArrayNArgumentsConstructorAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayBuiltinsAssembler::construct(this as *mut ArrayBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ArrayNArgumentsConstructorDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(this as *mut CodeAssembler, index as i32, loc)
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArrayNArgumentsConstructorAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayNArgumentsConstructorAssembler) {
        ArrayNArgumentsConstructorAssembler::destroy(this)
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
impl ArrayNoArgumentConstructorPackedSmiDontOverrideAssembler {
    pub unsafe fn generate_array_no_argument_constructor_packed_smi_dont_override_impl(this: *mut Self) {
        // The array_no_argument_constructor builtin family.
        ArrayBuiltinsAssembler::generate_array_no_argument_constructor(
            this as *mut ArrayBuiltinsAssembler,
            ElementsKind::PACKED_SMI_ELEMENTS,
            AllocationSiteOverrideMode::DONT_OVERRIDE,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ArrayBuiltinsAssembler::destroy(this as *mut ArrayBuiltinsAssembler); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArrayNoArgumentConstructor_PackedSmi_DontOverride(state: *mut CodeAssemblerState) {
        // The array_no_argument_constructor builtin family.
        rt::object!(assembler = ArrayNoArgumentConstructorPackedSmiDontOverrideAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ArrayNoArgumentConstructor_PackedSmi_DontOverride".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            1993,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::ArrayNoArgumentConstructor_PackedSmi_DontOverride,
        );
        ArrayNoArgumentConstructorPackedSmiDontOverrideAssembler::generate_array_no_argument_constructor_packed_smi_dont_override_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
impl ArrayNoArgumentConstructorPackedSmiDontOverrideAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayBuiltinsAssembler::construct(this as *mut ArrayBuiltinsAssembler, state);
        // The array_no_argument_constructor builtin family.
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArrayNoArgumentConstructorPackedSmiDontOverrideAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayNoArgumentConstructorPackedSmiDontOverrideAssembler) {
        ArrayNoArgumentConstructorPackedSmiDontOverrideAssembler::destroy(this)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayNoArgumentConstructorHoleySmiDontOverrideAssembler {
    pub base: ArrayBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl ArrayNoArgumentConstructorHoleySmiDontOverrideAssembler {
    pub unsafe fn generate_array_no_argument_constructor_holey_smi_dont_override_impl(this: *mut Self) {
        ArrayBuiltinsAssembler::generate_array_no_argument_constructor(
            this as *mut ArrayBuiltinsAssembler,
            ElementsKind::HOLEY_SMI_ELEMENTS,
            AllocationSiteOverrideMode::DONT_OVERRIDE,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ArrayBuiltinsAssembler::destroy(this as *mut ArrayBuiltinsAssembler); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArrayNoArgumentConstructor_HoleySmi_DontOverride(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ArrayNoArgumentConstructorHoleySmiDontOverrideAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ArrayNoArgumentConstructor_HoleySmi_DontOverride".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            1995,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::ArrayNoArgumentConstructor_HoleySmi_DontOverride,
        );
        ArrayNoArgumentConstructorHoleySmiDontOverrideAssembler::generate_array_no_argument_constructor_holey_smi_dont_override_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
impl ArrayNoArgumentConstructorHoleySmiDontOverrideAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayBuiltinsAssembler::construct(this as *mut ArrayBuiltinsAssembler, state);
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArrayNoArgumentConstructorHoleySmiDontOverrideAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayNoArgumentConstructorHoleySmiDontOverrideAssembler) {
        ArrayNoArgumentConstructorHoleySmiDontOverrideAssembler::destroy(this)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayNoArgumentConstructorPackedDontOverrideAssembler {
    pub base: ArrayBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl ArrayNoArgumentConstructorPackedDontOverrideAssembler {
    pub unsafe fn generate_array_no_argument_constructor_packed_dont_override_impl(this: *mut Self) {
        ArrayBuiltinsAssembler::generate_array_no_argument_constructor(
            this as *mut ArrayBuiltinsAssembler,
            ElementsKind::PACKED_ELEMENTS,
            AllocationSiteOverrideMode::DONT_OVERRIDE,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ArrayBuiltinsAssembler::destroy(this as *mut ArrayBuiltinsAssembler); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArrayNoArgumentConstructor_Packed_DontOverride(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ArrayNoArgumentConstructorPackedDontOverrideAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ArrayNoArgumentConstructor_Packed_DontOverride".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            1997,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::ArrayNoArgumentConstructor_Packed_DontOverride,
        );
        ArrayNoArgumentConstructorPackedDontOverrideAssembler::generate_array_no_argument_constructor_packed_dont_override_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
impl ArrayNoArgumentConstructorPackedDontOverrideAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayBuiltinsAssembler::construct(this as *mut ArrayBuiltinsAssembler, state);
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArrayNoArgumentConstructorPackedDontOverrideAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayNoArgumentConstructorPackedDontOverrideAssembler) {
        ArrayNoArgumentConstructorPackedDontOverrideAssembler::destroy(this)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayNoArgumentConstructorPackedDoubleDontOverrideAssembler {
    pub base: ArrayBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl ArrayNoArgumentConstructorPackedDoubleDontOverrideAssembler {
    pub unsafe fn generate_array_no_argument_constructor_packed_double_dont_override_impl(this: *mut Self) {
        ArrayBuiltinsAssembler::generate_array_no_argument_constructor(
            this as *mut ArrayBuiltinsAssembler,
            ElementsKind::PACKED_DOUBLE_ELEMENTS,
            AllocationSiteOverrideMode::DONT_OVERRIDE,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ArrayBuiltinsAssembler::destroy(this as *mut ArrayBuiltinsAssembler); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArrayNoArgumentConstructor_PackedDouble_DontOverride(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ArrayNoArgumentConstructorPackedDoubleDontOverrideAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ArrayNoArgumentConstructor_PackedDouble_DontOverride".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            1999,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::ArrayNoArgumentConstructor_PackedDouble_DontOverride,
        );
        ArrayNoArgumentConstructorPackedDoubleDontOverrideAssembler::generate_array_no_argument_constructor_packed_double_dont_override_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
impl ArrayNoArgumentConstructorPackedDoubleDontOverrideAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayBuiltinsAssembler::construct(this as *mut ArrayBuiltinsAssembler, state);
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArrayNoArgumentConstructorPackedDoubleDontOverrideAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayNoArgumentConstructorPackedDoubleDontOverrideAssembler) {
        ArrayNoArgumentConstructorPackedDoubleDontOverrideAssembler::destroy(this)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayNoArgumentConstructorHoleyDoubleDontOverrideAssembler {
    pub base: ArrayBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl ArrayNoArgumentConstructorHoleyDoubleDontOverrideAssembler {
    pub unsafe fn generate_array_no_argument_constructor_holey_double_dont_override_impl(this: *mut Self) {
        ArrayBuiltinsAssembler::generate_array_no_argument_constructor(
            this as *mut ArrayBuiltinsAssembler,
            ElementsKind::HOLEY_DOUBLE_ELEMENTS,
            AllocationSiteOverrideMode::DONT_OVERRIDE,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ArrayBuiltinsAssembler::destroy(this as *mut ArrayBuiltinsAssembler); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArrayNoArgumentConstructor_HoleyDouble_DontOverride(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ArrayNoArgumentConstructorHoleyDoubleDontOverrideAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ArrayNoArgumentConstructor_HoleyDouble_DontOverride".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            2001,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::ArrayNoArgumentConstructor_HoleyDouble_DontOverride,
        );
        ArrayNoArgumentConstructorHoleyDoubleDontOverrideAssembler::generate_array_no_argument_constructor_holey_double_dont_override_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
impl ArrayNoArgumentConstructorHoleyDoubleDontOverrideAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayBuiltinsAssembler::construct(this as *mut ArrayBuiltinsAssembler, state);
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArrayNoArgumentConstructorHoleyDoubleDontOverrideAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayNoArgumentConstructorHoleyDoubleDontOverrideAssembler) {
        ArrayNoArgumentConstructorHoleyDoubleDontOverrideAssembler::destroy(this)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayNoArgumentConstructorPackedSmiDisableAllocationSitesAssembler {
    pub base: ArrayBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl ArrayNoArgumentConstructorPackedSmiDisableAllocationSitesAssembler {
    pub unsafe fn generate_array_no_argument_constructor_packed_smi_disable_allocation_sites_impl(this: *mut Self) {
        ArrayBuiltinsAssembler::generate_array_no_argument_constructor(
            this as *mut ArrayBuiltinsAssembler,
            ElementsKind::PACKED_SMI_ELEMENTS,
            AllocationSiteOverrideMode::DISABLE_ALLOCATION_SITES,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ArrayBuiltinsAssembler::destroy(this as *mut ArrayBuiltinsAssembler); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArrayNoArgumentConstructor_PackedSmi_DisableAllocationSites(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ArrayNoArgumentConstructorPackedSmiDisableAllocationSitesAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ArrayNoArgumentConstructor_PackedSmi_DisableAllocationSites".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            2003,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::ArrayNoArgumentConstructor_PackedSmi_DisableAllocationSites,
        );
        ArrayNoArgumentConstructorPackedSmiDisableAllocationSitesAssembler::generate_array_no_argument_constructor_packed_smi_disable_allocation_sites_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
impl ArrayNoArgumentConstructorPackedSmiDisableAllocationSitesAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayBuiltinsAssembler::construct(this as *mut ArrayBuiltinsAssembler, state);
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArrayNoArgumentConstructorPackedSmiDisableAllocationSitesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayNoArgumentConstructorPackedSmiDisableAllocationSitesAssembler) {
        ArrayNoArgumentConstructorPackedSmiDisableAllocationSitesAssembler::destroy(this)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayNoArgumentConstructorHoleySmiDisableAllocationSitesAssembler {
    pub base: ArrayBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl ArrayNoArgumentConstructorHoleySmiDisableAllocationSitesAssembler {
    pub unsafe fn generate_array_no_argument_constructor_holey_smi_disable_allocation_sites_impl(this: *mut Self) {
        ArrayBuiltinsAssembler::generate_array_no_argument_constructor(
            this as *mut ArrayBuiltinsAssembler,
            ElementsKind::HOLEY_SMI_ELEMENTS,
            AllocationSiteOverrideMode::DISABLE_ALLOCATION_SITES,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ArrayBuiltinsAssembler::destroy(this as *mut ArrayBuiltinsAssembler); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArrayNoArgumentConstructor_HoleySmi_DisableAllocationSites(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ArrayNoArgumentConstructorHoleySmiDisableAllocationSitesAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ArrayNoArgumentConstructor_HoleySmi_DisableAllocationSites".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            2005,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::ArrayNoArgumentConstructor_HoleySmi_DisableAllocationSites,
        );
        ArrayNoArgumentConstructorHoleySmiDisableAllocationSitesAssembler::generate_array_no_argument_constructor_holey_smi_disable_allocation_sites_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
impl ArrayNoArgumentConstructorHoleySmiDisableAllocationSitesAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayBuiltinsAssembler::construct(this as *mut ArrayBuiltinsAssembler, state);
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArrayNoArgumentConstructorHoleySmiDisableAllocationSitesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayNoArgumentConstructorHoleySmiDisableAllocationSitesAssembler) {
        ArrayNoArgumentConstructorHoleySmiDisableAllocationSitesAssembler::destroy(this)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayNoArgumentConstructorPackedDisableAllocationSitesAssembler {
    pub base: ArrayBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl ArrayNoArgumentConstructorPackedDisableAllocationSitesAssembler {
    pub unsafe fn generate_array_no_argument_constructor_packed_disable_allocation_sites_impl(this: *mut Self) {
        ArrayBuiltinsAssembler::generate_array_no_argument_constructor(
            this as *mut ArrayBuiltinsAssembler,
            ElementsKind::PACKED_ELEMENTS,
            AllocationSiteOverrideMode::DISABLE_ALLOCATION_SITES,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ArrayBuiltinsAssembler::destroy(this as *mut ArrayBuiltinsAssembler); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArrayNoArgumentConstructor_Packed_DisableAllocationSites(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ArrayNoArgumentConstructorPackedDisableAllocationSitesAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ArrayNoArgumentConstructor_Packed_DisableAllocationSites".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            2007,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::ArrayNoArgumentConstructor_Packed_DisableAllocationSites,
        );
        ArrayNoArgumentConstructorPackedDisableAllocationSitesAssembler::generate_array_no_argument_constructor_packed_disable_allocation_sites_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
impl ArrayNoArgumentConstructorPackedDisableAllocationSitesAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayBuiltinsAssembler::construct(this as *mut ArrayBuiltinsAssembler, state);
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArrayNoArgumentConstructorPackedDisableAllocationSitesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayNoArgumentConstructorPackedDisableAllocationSitesAssembler) {
        ArrayNoArgumentConstructorPackedDisableAllocationSitesAssembler::destroy(this)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayNoArgumentConstructorHoleyDisableAllocationSitesAssembler {
    pub base: ArrayBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl ArrayNoArgumentConstructorHoleyDisableAllocationSitesAssembler {
    pub unsafe fn generate_array_no_argument_constructor_holey_disable_allocation_sites_impl(this: *mut Self) {
        ArrayBuiltinsAssembler::generate_array_no_argument_constructor(
            this as *mut ArrayBuiltinsAssembler,
            ElementsKind::HOLEY_ELEMENTS,
            AllocationSiteOverrideMode::DISABLE_ALLOCATION_SITES,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ArrayBuiltinsAssembler::destroy(this as *mut ArrayBuiltinsAssembler); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArrayNoArgumentConstructor_Holey_DisableAllocationSites(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ArrayNoArgumentConstructorHoleyDisableAllocationSitesAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ArrayNoArgumentConstructor_Holey_DisableAllocationSites".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            2009,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::ArrayNoArgumentConstructor_Holey_DisableAllocationSites,
        );
        ArrayNoArgumentConstructorHoleyDisableAllocationSitesAssembler::generate_array_no_argument_constructor_holey_disable_allocation_sites_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
impl ArrayNoArgumentConstructorHoleyDisableAllocationSitesAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayBuiltinsAssembler::construct(this as *mut ArrayBuiltinsAssembler, state);
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArrayNoArgumentConstructorHoleyDisableAllocationSitesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayNoArgumentConstructorHoleyDisableAllocationSitesAssembler) {
        ArrayNoArgumentConstructorHoleyDisableAllocationSitesAssembler::destroy(this)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayNoArgumentConstructorPackedDoubleDisableAllocationSitesAssembler {
    pub base: ArrayBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl ArrayNoArgumentConstructorPackedDoubleDisableAllocationSitesAssembler {
    pub unsafe fn generate_array_no_argument_constructor_packed_double_disable_allocation_sites_impl(this: *mut Self) {
        ArrayBuiltinsAssembler::generate_array_no_argument_constructor(
            this as *mut ArrayBuiltinsAssembler,
            ElementsKind::PACKED_DOUBLE_ELEMENTS,
            AllocationSiteOverrideMode::DISABLE_ALLOCATION_SITES,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ArrayBuiltinsAssembler::destroy(this as *mut ArrayBuiltinsAssembler); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArrayNoArgumentConstructor_PackedDouble_DisableAllocationSites(state: *mut CodeAssemblerState) {
        rt::object!(
            assembler = ArrayNoArgumentConstructorPackedDoubleDisableAllocationSitesAssembler::construct(state)
        );
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ArrayNoArgumentConstructor_PackedDouble_DisableAllocationSites".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            2011,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::ArrayNoArgumentConstructor_PackedDouble_DisableAllocationSites,
        );
        ArrayNoArgumentConstructorPackedDoubleDisableAllocationSitesAssembler::generate_array_no_argument_constructor_packed_double_disable_allocation_sites_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
impl ArrayNoArgumentConstructorPackedDoubleDisableAllocationSitesAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayBuiltinsAssembler::construct(this as *mut ArrayBuiltinsAssembler, state);
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArrayNoArgumentConstructorPackedDoubleDisableAllocationSitesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayNoArgumentConstructorPackedDoubleDisableAllocationSitesAssembler) {
        ArrayNoArgumentConstructorPackedDoubleDisableAllocationSitesAssembler::destroy(this)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayNoArgumentConstructorHoleyDoubleDisableAllocationSitesAssembler {
    pub base: ArrayBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl ArrayNoArgumentConstructorHoleyDoubleDisableAllocationSitesAssembler {
    pub unsafe fn generate_array_no_argument_constructor_holey_double_disable_allocation_sites_impl(this: *mut Self) {
        ArrayBuiltinsAssembler::generate_array_no_argument_constructor(
            this as *mut ArrayBuiltinsAssembler,
            ElementsKind::HOLEY_DOUBLE_ELEMENTS,
            AllocationSiteOverrideMode::DISABLE_ALLOCATION_SITES,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ArrayBuiltinsAssembler::destroy(this as *mut ArrayBuiltinsAssembler); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArrayNoArgumentConstructor_HoleyDouble_DisableAllocationSites(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ArrayNoArgumentConstructorHoleyDoubleDisableAllocationSitesAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ArrayNoArgumentConstructor_HoleyDouble_DisableAllocationSites".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            2013,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::ArrayNoArgumentConstructor_HoleyDouble_DisableAllocationSites,
        );
        ArrayNoArgumentConstructorHoleyDoubleDisableAllocationSitesAssembler::generate_array_no_argument_constructor_holey_double_disable_allocation_sites_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
impl ArrayNoArgumentConstructorHoleyDoubleDisableAllocationSitesAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayBuiltinsAssembler::construct(this as *mut ArrayBuiltinsAssembler, state);
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArrayNoArgumentConstructorHoleyDoubleDisableAllocationSitesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayNoArgumentConstructorHoleyDoubleDisableAllocationSitesAssembler) {
        ArrayNoArgumentConstructorHoleyDoubleDisableAllocationSitesAssembler::destroy(this)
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
impl ArraySingleArgumentConstructorPackedSmiDontOverrideAssembler {
    pub unsafe fn generate_array_single_argument_constructor_packed_smi_dont_override_impl(this: *mut Self) {
        // The array_single_argument_constructor builtin family.
        ArrayBuiltinsAssembler::generate_array_single_argument_constructor(
            this as *mut ArrayBuiltinsAssembler,
            ElementsKind::PACKED_SMI_ELEMENTS,
            AllocationSiteOverrideMode::DONT_OVERRIDE,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ArrayBuiltinsAssembler::destroy(this as *mut ArrayBuiltinsAssembler); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArraySingleArgumentConstructor_PackedSmi_DontOverride(state: *mut CodeAssemblerState) {
        // The array_single_argument_constructor builtin family.
        rt::object!(assembler = ArraySingleArgumentConstructorPackedSmiDontOverrideAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ArraySingleArgumentConstructor_PackedSmi_DontOverride".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            2017,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::ArraySingleArgumentConstructor_PackedSmi_DontOverride,
        );
        ArraySingleArgumentConstructorPackedSmiDontOverrideAssembler::generate_array_single_argument_constructor_packed_smi_dont_override_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
impl ArraySingleArgumentConstructorPackedSmiDontOverrideAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayBuiltinsAssembler::construct(this as *mut ArrayBuiltinsAssembler, state);
        // The array_single_argument_constructor builtin family.
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArraySingleArgumentConstructorPackedSmiDontOverrideAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArraySingleArgumentConstructorPackedSmiDontOverrideAssembler) {
        ArraySingleArgumentConstructorPackedSmiDontOverrideAssembler::destroy(this)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArraySingleArgumentConstructorHoleySmiDontOverrideAssembler {
    pub base: ArrayBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl ArraySingleArgumentConstructorHoleySmiDontOverrideAssembler {
    pub unsafe fn generate_array_single_argument_constructor_holey_smi_dont_override_impl(this: *mut Self) {
        ArrayBuiltinsAssembler::generate_array_single_argument_constructor(
            this as *mut ArrayBuiltinsAssembler,
            ElementsKind::HOLEY_SMI_ELEMENTS,
            AllocationSiteOverrideMode::DONT_OVERRIDE,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ArrayBuiltinsAssembler::destroy(this as *mut ArrayBuiltinsAssembler); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArraySingleArgumentConstructor_HoleySmi_DontOverride(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ArraySingleArgumentConstructorHoleySmiDontOverrideAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ArraySingleArgumentConstructor_HoleySmi_DontOverride".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            2019,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::ArraySingleArgumentConstructor_HoleySmi_DontOverride,
        );
        ArraySingleArgumentConstructorHoleySmiDontOverrideAssembler::generate_array_single_argument_constructor_holey_smi_dont_override_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
impl ArraySingleArgumentConstructorHoleySmiDontOverrideAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayBuiltinsAssembler::construct(this as *mut ArrayBuiltinsAssembler, state);
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArraySingleArgumentConstructorHoleySmiDontOverrideAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArraySingleArgumentConstructorHoleySmiDontOverrideAssembler) {
        ArraySingleArgumentConstructorHoleySmiDontOverrideAssembler::destroy(this)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArraySingleArgumentConstructorPackedDontOverrideAssembler {
    pub base: ArrayBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl ArraySingleArgumentConstructorPackedDontOverrideAssembler {
    pub unsafe fn generate_array_single_argument_constructor_packed_dont_override_impl(this: *mut Self) {
        ArrayBuiltinsAssembler::generate_array_single_argument_constructor(
            this as *mut ArrayBuiltinsAssembler,
            ElementsKind::PACKED_ELEMENTS,
            AllocationSiteOverrideMode::DONT_OVERRIDE,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ArrayBuiltinsAssembler::destroy(this as *mut ArrayBuiltinsAssembler); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArraySingleArgumentConstructor_Packed_DontOverride(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ArraySingleArgumentConstructorPackedDontOverrideAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ArraySingleArgumentConstructor_Packed_DontOverride".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            2021,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::ArraySingleArgumentConstructor_Packed_DontOverride,
        );
        ArraySingleArgumentConstructorPackedDontOverrideAssembler::generate_array_single_argument_constructor_packed_dont_override_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
impl ArraySingleArgumentConstructorPackedDontOverrideAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayBuiltinsAssembler::construct(this as *mut ArrayBuiltinsAssembler, state);
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArraySingleArgumentConstructorPackedDontOverrideAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArraySingleArgumentConstructorPackedDontOverrideAssembler) {
        ArraySingleArgumentConstructorPackedDontOverrideAssembler::destroy(this)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArraySingleArgumentConstructorPackedDoubleDontOverrideAssembler {
    pub base: ArrayBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl ArraySingleArgumentConstructorPackedDoubleDontOverrideAssembler {
    pub unsafe fn generate_array_single_argument_constructor_packed_double_dont_override_impl(this: *mut Self) {
        ArrayBuiltinsAssembler::generate_array_single_argument_constructor(
            this as *mut ArrayBuiltinsAssembler,
            ElementsKind::PACKED_DOUBLE_ELEMENTS,
            AllocationSiteOverrideMode::DONT_OVERRIDE,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ArrayBuiltinsAssembler::destroy(this as *mut ArrayBuiltinsAssembler); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArraySingleArgumentConstructor_PackedDouble_DontOverride(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ArraySingleArgumentConstructorPackedDoubleDontOverrideAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ArraySingleArgumentConstructor_PackedDouble_DontOverride".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            2023,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::ArraySingleArgumentConstructor_PackedDouble_DontOverride,
        );
        ArraySingleArgumentConstructorPackedDoubleDontOverrideAssembler::generate_array_single_argument_constructor_packed_double_dont_override_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
impl ArraySingleArgumentConstructorPackedDoubleDontOverrideAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayBuiltinsAssembler::construct(this as *mut ArrayBuiltinsAssembler, state);
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArraySingleArgumentConstructorPackedDoubleDontOverrideAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArraySingleArgumentConstructorPackedDoubleDontOverrideAssembler) {
        ArraySingleArgumentConstructorPackedDoubleDontOverrideAssembler::destroy(this)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArraySingleArgumentConstructorHoleyDoubleDontOverrideAssembler {
    pub base: ArrayBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl ArraySingleArgumentConstructorHoleyDoubleDontOverrideAssembler {
    pub unsafe fn generate_array_single_argument_constructor_holey_double_dont_override_impl(this: *mut Self) {
        ArrayBuiltinsAssembler::generate_array_single_argument_constructor(
            this as *mut ArrayBuiltinsAssembler,
            ElementsKind::HOLEY_DOUBLE_ELEMENTS,
            AllocationSiteOverrideMode::DONT_OVERRIDE,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ArrayBuiltinsAssembler::destroy(this as *mut ArrayBuiltinsAssembler); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArraySingleArgumentConstructor_HoleyDouble_DontOverride(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ArraySingleArgumentConstructorHoleyDoubleDontOverrideAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ArraySingleArgumentConstructor_HoleyDouble_DontOverride".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            2025,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::ArraySingleArgumentConstructor_HoleyDouble_DontOverride,
        );
        ArraySingleArgumentConstructorHoleyDoubleDontOverrideAssembler::generate_array_single_argument_constructor_holey_double_dont_override_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
impl ArraySingleArgumentConstructorHoleyDoubleDontOverrideAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayBuiltinsAssembler::construct(this as *mut ArrayBuiltinsAssembler, state);
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArraySingleArgumentConstructorHoleyDoubleDontOverrideAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArraySingleArgumentConstructorHoleyDoubleDontOverrideAssembler) {
        ArraySingleArgumentConstructorHoleyDoubleDontOverrideAssembler::destroy(this)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArraySingleArgumentConstructorPackedSmiDisableAllocationSitesAssembler {
    pub base: ArrayBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl ArraySingleArgumentConstructorPackedSmiDisableAllocationSitesAssembler {
    pub unsafe fn generate_array_single_argument_constructor_packed_smi_disable_allocation_sites_impl(this: *mut Self) {
        ArrayBuiltinsAssembler::generate_array_single_argument_constructor(
            this as *mut ArrayBuiltinsAssembler,
            ElementsKind::PACKED_SMI_ELEMENTS,
            AllocationSiteOverrideMode::DISABLE_ALLOCATION_SITES,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ArrayBuiltinsAssembler::destroy(this as *mut ArrayBuiltinsAssembler); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArraySingleArgumentConstructor_PackedSmi_DisableAllocationSites(state: *mut CodeAssemblerState) {
        rt::object!(
            assembler = ArraySingleArgumentConstructorPackedSmiDisableAllocationSitesAssembler::construct(state)
        );
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ArraySingleArgumentConstructor_PackedSmi_DisableAllocationSites".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            2027,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::ArraySingleArgumentConstructor_PackedSmi_DisableAllocationSites,
        );
        ArraySingleArgumentConstructorPackedSmiDisableAllocationSitesAssembler::generate_array_single_argument_constructor_packed_smi_disable_allocation_sites_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
impl ArraySingleArgumentConstructorPackedSmiDisableAllocationSitesAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayBuiltinsAssembler::construct(this as *mut ArrayBuiltinsAssembler, state);
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArraySingleArgumentConstructorPackedSmiDisableAllocationSitesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArraySingleArgumentConstructorPackedSmiDisableAllocationSitesAssembler) {
        ArraySingleArgumentConstructorPackedSmiDisableAllocationSitesAssembler::destroy(this)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArraySingleArgumentConstructorHoleySmiDisableAllocationSitesAssembler {
    pub base: ArrayBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl ArraySingleArgumentConstructorHoleySmiDisableAllocationSitesAssembler {
    pub unsafe fn generate_array_single_argument_constructor_holey_smi_disable_allocation_sites_impl(this: *mut Self) {
        ArrayBuiltinsAssembler::generate_array_single_argument_constructor(
            this as *mut ArrayBuiltinsAssembler,
            ElementsKind::HOLEY_SMI_ELEMENTS,
            AllocationSiteOverrideMode::DISABLE_ALLOCATION_SITES,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ArrayBuiltinsAssembler::destroy(this as *mut ArrayBuiltinsAssembler); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArraySingleArgumentConstructor_HoleySmi_DisableAllocationSites(state: *mut CodeAssemblerState) {
        rt::object!(
            assembler = ArraySingleArgumentConstructorHoleySmiDisableAllocationSitesAssembler::construct(state)
        );
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ArraySingleArgumentConstructor_HoleySmi_DisableAllocationSites".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            2029,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::ArraySingleArgumentConstructor_HoleySmi_DisableAllocationSites,
        );
        ArraySingleArgumentConstructorHoleySmiDisableAllocationSitesAssembler::generate_array_single_argument_constructor_holey_smi_disable_allocation_sites_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
impl ArraySingleArgumentConstructorHoleySmiDisableAllocationSitesAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayBuiltinsAssembler::construct(this as *mut ArrayBuiltinsAssembler, state);
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArraySingleArgumentConstructorHoleySmiDisableAllocationSitesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArraySingleArgumentConstructorHoleySmiDisableAllocationSitesAssembler) {
        ArraySingleArgumentConstructorHoleySmiDisableAllocationSitesAssembler::destroy(this)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArraySingleArgumentConstructorPackedDisableAllocationSitesAssembler {
    pub base: ArrayBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl ArraySingleArgumentConstructorPackedDisableAllocationSitesAssembler {
    pub unsafe fn generate_array_single_argument_constructor_packed_disable_allocation_sites_impl(this: *mut Self) {
        ArrayBuiltinsAssembler::generate_array_single_argument_constructor(
            this as *mut ArrayBuiltinsAssembler,
            ElementsKind::PACKED_ELEMENTS,
            AllocationSiteOverrideMode::DISABLE_ALLOCATION_SITES,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ArrayBuiltinsAssembler::destroy(this as *mut ArrayBuiltinsAssembler); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArraySingleArgumentConstructor_Packed_DisableAllocationSites(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ArraySingleArgumentConstructorPackedDisableAllocationSitesAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ArraySingleArgumentConstructor_Packed_DisableAllocationSites".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            2031,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::ArraySingleArgumentConstructor_Packed_DisableAllocationSites,
        );
        ArraySingleArgumentConstructorPackedDisableAllocationSitesAssembler::generate_array_single_argument_constructor_packed_disable_allocation_sites_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
impl ArraySingleArgumentConstructorPackedDisableAllocationSitesAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayBuiltinsAssembler::construct(this as *mut ArrayBuiltinsAssembler, state);
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArraySingleArgumentConstructorPackedDisableAllocationSitesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArraySingleArgumentConstructorPackedDisableAllocationSitesAssembler) {
        ArraySingleArgumentConstructorPackedDisableAllocationSitesAssembler::destroy(this)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArraySingleArgumentConstructorHoleyDisableAllocationSitesAssembler {
    pub base: ArrayBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl ArraySingleArgumentConstructorHoleyDisableAllocationSitesAssembler {
    pub unsafe fn generate_array_single_argument_constructor_holey_disable_allocation_sites_impl(this: *mut Self) {
        ArrayBuiltinsAssembler::generate_array_single_argument_constructor(
            this as *mut ArrayBuiltinsAssembler,
            ElementsKind::HOLEY_ELEMENTS,
            AllocationSiteOverrideMode::DISABLE_ALLOCATION_SITES,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ArrayBuiltinsAssembler::destroy(this as *mut ArrayBuiltinsAssembler); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArraySingleArgumentConstructor_Holey_DisableAllocationSites(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ArraySingleArgumentConstructorHoleyDisableAllocationSitesAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ArraySingleArgumentConstructor_Holey_DisableAllocationSites".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            2033,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::ArraySingleArgumentConstructor_Holey_DisableAllocationSites,
        );
        ArraySingleArgumentConstructorHoleyDisableAllocationSitesAssembler::generate_array_single_argument_constructor_holey_disable_allocation_sites_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
impl ArraySingleArgumentConstructorHoleyDisableAllocationSitesAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayBuiltinsAssembler::construct(this as *mut ArrayBuiltinsAssembler, state);
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArraySingleArgumentConstructorHoleyDisableAllocationSitesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArraySingleArgumentConstructorHoleyDisableAllocationSitesAssembler) {
        ArraySingleArgumentConstructorHoleyDisableAllocationSitesAssembler::destroy(this)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArraySingleArgumentConstructorPackedDoubleDisableAllocationSitesAssembler {
    pub base: ArrayBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl ArraySingleArgumentConstructorPackedDoubleDisableAllocationSitesAssembler {
    pub unsafe fn generate_array_single_argument_constructor_packed_double_disable_allocation_sites_impl(
        this: *mut Self,
    ) {
        ArrayBuiltinsAssembler::generate_array_single_argument_constructor(
            this as *mut ArrayBuiltinsAssembler,
            ElementsKind::PACKED_DOUBLE_ELEMENTS,
            AllocationSiteOverrideMode::DISABLE_ALLOCATION_SITES,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ArrayBuiltinsAssembler::destroy(this as *mut ArrayBuiltinsAssembler); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArraySingleArgumentConstructor_PackedDouble_DisableAllocationSites(state: *mut CodeAssemblerState) {
        rt::object!(
            assembler = ArraySingleArgumentConstructorPackedDoubleDisableAllocationSitesAssembler::construct(state)
        );
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ArraySingleArgumentConstructor_PackedDouble_DisableAllocationSites".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            2035,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::ArraySingleArgumentConstructor_PackedDouble_DisableAllocationSites,
        );
        ArraySingleArgumentConstructorPackedDoubleDisableAllocationSitesAssembler::generate_array_single_argument_constructor_packed_double_disable_allocation_sites_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
impl ArraySingleArgumentConstructorPackedDoubleDisableAllocationSitesAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayBuiltinsAssembler::construct(this as *mut ArrayBuiltinsAssembler, state);
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArraySingleArgumentConstructorPackedDoubleDisableAllocationSitesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArraySingleArgumentConstructorPackedDoubleDisableAllocationSitesAssembler) {
        ArraySingleArgumentConstructorPackedDoubleDisableAllocationSitesAssembler::destroy(this)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArraySingleArgumentConstructorHoleyDoubleDisableAllocationSitesAssembler {
    pub base: ArrayBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl ArraySingleArgumentConstructorHoleyDoubleDisableAllocationSitesAssembler {
    pub unsafe fn generate_array_single_argument_constructor_holey_double_disable_allocation_sites_impl(
        this: *mut Self,
    ) {
        ArrayBuiltinsAssembler::generate_array_single_argument_constructor(
            this as *mut ArrayBuiltinsAssembler,
            ElementsKind::HOLEY_DOUBLE_ELEMENTS,
            AllocationSiteOverrideMode::DISABLE_ALLOCATION_SITES,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ArrayBuiltinsAssembler::destroy(this as *mut ArrayBuiltinsAssembler); }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn ArraySingleArgumentConstructor_HoleyDouble_DisableAllocationSites(state: *mut CodeAssemblerState) {
        rt::object!(
            assembler = ArraySingleArgumentConstructorHoleyDoubleDisableAllocationSitesAssembler::construct(state)
        );
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ArraySingleArgumentConstructor_HoleyDouble_DisableAllocationSites".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            2037,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::ArraySingleArgumentConstructor_HoleyDouble_DisableAllocationSites,
        );
        ArraySingleArgumentConstructorHoleyDoubleDisableAllocationSitesAssembler::generate_array_single_argument_constructor_holey_double_disable_allocation_sites_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
impl ArraySingleArgumentConstructorHoleyDoubleDisableAllocationSitesAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ArrayBuiltinsAssembler::construct(this as *mut ArrayBuiltinsAssembler, state);
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for ArraySingleArgumentConstructorHoleyDoubleDisableAllocationSitesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArraySingleArgumentConstructorHoleyDoubleDisableAllocationSitesAssembler) {
        ArraySingleArgumentConstructorHoleyDoubleDisableAllocationSitesAssembler::destroy(this)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlowBoilerplateCloneAssembler {
    pub base: CodeStubAssembler,
}

#[cfg(feature = "builtins")]
impl SlowBoilerplateCloneAssembler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    /// If `item` is an object or an array, deep-clone it and jump to `cloned`.
    #[inline]
    pub unsafe fn clone_if_object_or_array(
        this: *mut Self,
        item: TNode<Object>,
        clone: *mut TypedCodeAssemblerVariable<Object>,
        current_allocation_site: *mut TypedCodeAssemblerVariable<Object>,
        context: TNode<Context>,
        cloned: *mut CodeAssemblerLabel,
        not_cloned: *mut CodeAssemblerLabel,
        bailout: *mut CodeAssemblerLabel,
    ) {
        rt::object!(
            is_object = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*this).base.base_code_assembler,
                current_allocation_site as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            is_array = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*this).base.base_code_assembler,
                current_allocation_site as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                this as *mut CodeStubAssembler,
                TNode::<MaybeObject>::from_t_node_object(item),
            )),
            not_cloned,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_js_array(
                this as *mut CodeStubAssembler,
                cast_2!(this, item),
            )),
            is_array,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_js_object(
                this as *mut CodeStubAssembler,
                cast_2!(this, item),
            )),
            is_object,
            GotoHint::None,
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, not_cloned);
        bind!(this, is_array);
        // Consume the next AllocationSite. All objects inside this array, as well
        // as all sibling objects (until a new array is encountered) will use this
        // AllocationSite. E.g., in [1, 2, {a: 3}, [4, 5], {b: 6}], the object {a:
        // 3} uses the topmost AllocationSite, and the object {b: 6} uses the
        // AllocationSite of [4, 5].
        TypedCodeAssemblerVariable::<Object>::assign(
            current_allocation_site,
            CodeStubAssembler::load_nested_allocation_site(
                this as *mut CodeStubAssembler,
                <CodeAssemblerCheckedNode<Object, true>>::to_allocation_site_t_node(&mut CodeAssembler::cast_t_node::<
                    Object,
                >(
                    &raw mut (*this).base.base_code_assembler,
                    TypedCodeAssemblerVariable::<Object>::value(current_allocation_site),
                    rt::EMPTY.as_ptr(),
                )),
            ),
        );
        // Ensure we're consuming the AllocationSites in the correct order.
        let clone_and_next_allocation_site = CodeAssembler::call_builtin::<Object, Object, PairT<Object, Object>>(
            &raw mut (*this).base.base_code_assembler,
            builtin::CreateArrayFromSlowBoilerplateHelper,
            TNode::<Object>::from_t_node_context(context),
            TypedCodeAssemblerVariable::<Object>::value(current_allocation_site),
            item,
        );
        TypedCodeAssemblerVariable::<Object>::assign(
            clone,
            CodeAssembler::projection::<Object, Object, Object, 0>(
                &raw mut (*this).base.base_code_assembler,
                clone_and_next_allocation_site,
            ),
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_undefined(
                this as *mut CodeStubAssembler,
                TypedCodeAssemblerVariable::<Object>::value(clone),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1068_VALUE.p() }),
            )),
            bailout,
            GotoHint::None,
        );
        TypedCodeAssemblerVariable::<Object>::assign(
            current_allocation_site,
            CodeAssembler::projection::<Object, Object, Object, 1>(
                &raw mut (*this).base.base_code_assembler,
                clone_and_next_allocation_site,
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, cloned);
        bind!(this, is_object);
        let clone_and_next_allocation_site = CodeAssembler::call_builtin::<Object, Object, PairT<Object, Object>>(
            &raw mut (*this).base.base_code_assembler,
            builtin::CreateObjectFromSlowBoilerplateHelper,
            TNode::<Object>::from_t_node_context(context),
            TypedCodeAssemblerVariable::<Object>::value(current_allocation_site),
            item,
        );
        TypedCodeAssemblerVariable::<Object>::assign(
            clone,
            CodeAssembler::projection::<Object, Object, Object, 0>(
                &raw mut (*this).base.base_code_assembler,
                clone_and_next_allocation_site,
            ),
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_undefined(
                this as *mut CodeStubAssembler,
                TypedCodeAssemblerVariable::<Object>::value(clone),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_88_VALUE.p() }),
            )),
            bailout,
            GotoHint::None,
        );
        TypedCodeAssemblerVariable::<Object>::assign(
            current_allocation_site,
            CodeAssembler::projection::<Object, Object, Object, 1>(
                &raw mut (*this).base.base_code_assembler,
                clone_and_next_allocation_site,
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, cloned);
    }

    #[inline]
    pub unsafe fn clone_elements_of_fixed_array(
        this: *mut Self,
        mut elements: TNode<FixedArrayBase>,
        length: TNode<Uint32T>,
        elements_kind: TNode<Int32T>,
        current_allocation_site: *mut TypedCodeAssemblerVariable<Object>,
        mut context: TNode<Context>,
        done: *mut CodeAssemblerLabel,
        mut bailout: *mut CodeAssemblerLabel,
    ) {
        let loop_body = CloneElementsOfFixedArrayClosure {
            this_: this,
            current_allocation_site,
            elements: &raw mut elements,
            context: &raw mut context,
            bailout: &raw mut bailout,
        };
        let loop_vars = CodeAssemblerVariableList::with_list(
            initializer_list::of(&[current_allocation_site as *mut CodeAssemblerVariable]),
            CodeAssembler::zone(&raw const (*this).base.base_code_assembler),
        );
        {
            rt::temp!(t, function<*const __policy_storage, *mut TNode<IntPtrT>>);
            CodeStubAssembler::build_fast_loop_code_assembler_variable_list::<
                IntPtrT,
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(
                this as *mut CodeStubAssembler,
                &raw const loop_vars,
                CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 0),
                CodeAssembler::signed_word_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<WordT>::from_t_node_uint_ptr_t(CodeAssembler::change_uint32_to_word(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<Word32T>::from_t_node_uint32_t(length),
                    )),
                ),
                {
                    function::<*const __policy_storage, *mut TNode<IntPtrT>>::construct::<
                        CloneElementsOfFixedArrayClosure,
                    >(t.p(), loop_body);
                    t.live()
                },
                1,
                CodeStubAssembler::LOOP_UNROLLING,
                IndexAdvanceMode::Post,
            );
        }
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CloneElementsOfFixedArrayClosure {
    pub this_: *mut SlowBoilerplateCloneAssembler,
    pub current_allocation_site: *mut TypedCodeAssemblerVariable<Object>,
    pub elements: *mut TNode<FixedArrayBase>,
    pub context: *mut TNode<Context>,
    pub bailout: *mut *mut CodeAssemblerLabel,
}

#[cfg(feature = "builtins")]
impl CloneElementsOfFixedArrayClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, index: TNode<IntPtrT>) {
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            clone = TypedCodeAssemblerVariable::<Object>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
                &raw mut (*(*this).this_).base.base_code_assembler
            )
        );
        rt::object!(
            cloned = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*(*this).this_).base.base_code_assembler,
                clone as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            done_with_element = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*(*this).this_).base.base_code_assembler,
                (*this).current_allocation_site as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let element = CodeStubAssembler::load_fixed_array_element_t_node::<IntPtrT>(
            (*this).this_ as *mut CodeStubAssembler,
            <CodeAssemblerCheckedNode<FixedArrayBase, true>>::to_fixed_array_t_node(&mut CodeAssembler::cast_t_node::<
                FixedArrayBase,
            >(
                &raw mut (*(*this).this_).base.base_code_assembler,
                *(*this).elements,
                rt::EMPTY.as_ptr(),
            )),
            index,
            0,
            CheckBounds::Always,
        );
        SlowBoilerplateCloneAssembler::clone_if_object_or_array(
            (*this).this_,
            element,
            clone,
            (*this).current_allocation_site,
            *(*this).context,
            cloned,
            done_with_element,
            *(*this).bailout,
        );
        bind_4!(this, cloned);
        CodeStubAssembler::store_fixed_array_element_t_node_object::<IntPtrT>(
            (*this).this_ as *mut CodeStubAssembler,
            <CodeAssemblerCheckedNode<FixedArrayBase, true>>::to_fixed_array_t_node(&mut CodeAssembler::cast_t_node::<
                FixedArrayBase,
            >(
                &raw mut (*(*this).this_).base.base_code_assembler,
                *(*this).elements,
                rt::EMPTY.as_ptr(),
            )),
            index,
            TypedCodeAssemblerVariable::<Object>::value(clone),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            0,
            CheckBounds::Always,
        );
        CodeAssembler::goto(&raw mut (*(*this).this_).base.base_code_assembler, done_with_element);
        bind_4!(this, done_with_element);
    }
}

#[cfg(feature = "builtins")]
rt::forward!(CloneElementsOfFixedArrayClosure as CallWithArgs<TNode<IntPtrT>, ()>: call(this: *const Self, index: TNode<IntPtrT>) = Self::call);

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn CreateArrayFromSlowBoilerplate(state: *mut CodeAssemblerState) {
        rt::object!(assembler = CreateArrayFromSlowBoilerplateAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"CreateArrayFromSlowBoilerplate".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            2132,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base,
            builtin::CreateArrayFromSlowBoilerplate,
        );
        CreateArrayFromSlowBoilerplateAssembler::generate_create_array_from_slow_boilerplate_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateArrayFromSlowBoilerplateAssembler {
    pub base: SlowBoilerplateCloneAssembler,
}

#[cfg(feature = "builtins")]
impl CreateArrayFromSlowBoilerplateAssembler {
    pub unsafe fn generate_create_array_from_slow_boilerplate_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_6::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_743_VALUE.p() }),
        );
        let feedback_vector = Self::parameter::<FeedbackVector>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_6::FeedbackVector,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1775_VALUE.p() }),
        );
        let slot = Self::parameter::<TaggedIndex>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_6::Slot,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_815_VALUE.p() }),
        );
        rt::object!(
            call_runtime = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let maybe_allocation_site =
            <CodeAssemblerCheckedNode<MaybeObject, true>>::to_object_t_node(&mut CodeAssembler::cast_t_node::<
                MaybeObject,
            >(
                &raw mut (*this).base.base.base_code_assembler,
                CodeStubAssembler::load_feedback_vector_slot::<TaggedIndex>(
                    &raw mut (*this).base.base,
                    feedback_vector,
                    slot,
                    0,
                ),
                rt::EMPTY.as_ptr(),
            ));
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::has_boilerplate(
                &raw mut (*this).base.base,
                maybe_allocation_site,
            )),
            call_runtime,
            GotoHint::None,
        );
        let allocation_site =
            <CodeAssemblerCheckedNode<Object, true>>::to_allocation_site_t_node(&mut CodeAssembler::cast_t_node::<
                Object,
            >(
                &raw mut (*this).base.base.base_code_assembler,
                maybe_allocation_site,
                rt::EMPTY.as_ptr(),
            ));
        let boilerplate = <CodeAssemblerCheckedNode<JSObject, true>>::to_js_array_t_node(
            &mut CodeAssembler::cast_t_node::<JSObject>(
                &raw mut (*this).base.base.base_code_assembler,
                CodeStubAssembler::load_boilerplate(&raw mut (*this).base.base, allocation_site),
                rt::EMPTY.as_ptr(),
            ),
        );
        let clone_and_next_allocation_site =
            CodeAssembler::call_builtin::<AllocationSite, JSArray, PairT<Object, Object>>(
                &raw mut (*this).base.base.base_code_assembler,
                builtin::CreateArrayFromSlowBoilerplateHelper,
                TNode::<Object>::from_t_node_context(context),
                allocation_site,
                boilerplate,
            );
        let result = CodeAssembler::projection::<Object, Object, Object, 0>(
            &raw mut (*this).base.base.base_code_assembler,
            clone_and_next_allocation_site,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_undefined(
                &raw mut (*this).base.base,
                result,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_538_VALUE.p() }),
            )),
            call_runtime,
            GotoHint::None,
        );
        CodeAssembler::return_(&raw mut (*this).base.base.base_code_assembler, result);
        bind_2!(this, call_runtime);
        let boilerplate_descriptor = Self::parameter::<ArrayBoilerplateDescription>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_6::BoilerplateDescriptor,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1676_VALUE.p() }),
        );
        let flags = Self::parameter::<Smi>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_6::Flags,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1783_VALUE.p() }),
        );
        let result = CodeAssembler::call_runtime_t_node::<
            FeedbackVector,
            TaggedIndex,
            ArrayBoilerplateDescription,
            Smi,
            Object,
        >(
            &raw mut (*this).base.base.base_code_assembler,
            FunctionId::CreateArrayLiteral,
            TNode::<Object>::from_t_node_context(context),
            feedback_vector,
            slot,
            boilerplate_descriptor,
            flags,
        );
        CodeAssembler::return_(&raw mut (*this).base.base.base_code_assembler, result);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SlowBoilerplateCloneAssembler::destroy(this as *mut SlowBoilerplateCloneAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        SlowBoilerplateCloneAssembler::construct(this as *mut SlowBoilerplateCloneAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_6,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for CreateArrayFromSlowBoilerplateAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateArrayFromSlowBoilerplateAssembler) {
        CreateArrayFromSlowBoilerplateAssembler::destroy(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn CreateObjectFromSlowBoilerplate(state: *mut CodeAssemblerState) {
        rt::object!(assembler = CreateObjectFromSlowBoilerplateAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"CreateObjectFromSlowBoilerplate".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            2168,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base,
            builtin::CreateObjectFromSlowBoilerplate,
        );
        CreateObjectFromSlowBoilerplateAssembler::generate_create_object_from_slow_boilerplate_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateObjectFromSlowBoilerplateAssembler {
    pub base: SlowBoilerplateCloneAssembler,
}

#[cfg(feature = "builtins")]
impl CreateObjectFromSlowBoilerplateAssembler {
    pub unsafe fn generate_create_object_from_slow_boilerplate_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_7::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_879_VALUE.p() }),
        );
        let feedback_vector = Self::parameter::<FeedbackVector>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_7::FeedbackVector,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2009_VALUE.p() }),
        );
        let slot = Self::parameter::<TaggedIndex>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_7::Slot,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1763_VALUE.p() }),
        );
        rt::object!(
            call_runtime = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let maybe_allocation_site =
            <CodeAssemblerCheckedNode<MaybeObject, true>>::to_object_t_node(&mut CodeAssembler::cast_t_node::<
                MaybeObject,
            >(
                &raw mut (*this).base.base.base_code_assembler,
                CodeStubAssembler::load_feedback_vector_slot::<TaggedIndex>(
                    &raw mut (*this).base.base,
                    feedback_vector,
                    slot,
                    0,
                ),
                rt::EMPTY.as_ptr(),
            ));
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::has_boilerplate(
                &raw mut (*this).base.base,
                maybe_allocation_site,
            )),
            call_runtime,
            GotoHint::None,
        );
        let allocation_site =
            <CodeAssemblerCheckedNode<Object, true>>::to_allocation_site_t_node(&mut CodeAssembler::cast_t_node::<
                Object,
            >(
                &raw mut (*this).base.base.base_code_assembler,
                maybe_allocation_site,
                rt::EMPTY.as_ptr(),
            ));
        let boilerplate = CodeStubAssembler::load_boilerplate(&raw mut (*this).base.base, allocation_site);
        let clone_and_next_allocation_site =
            CodeAssembler::call_builtin::<AllocationSite, JSObject, PairT<Object, Object>>(
                &raw mut (*this).base.base.base_code_assembler,
                builtin::CreateObjectFromSlowBoilerplateHelper,
                TNode::<Object>::from_t_node_context(context),
                allocation_site,
                boilerplate,
            );
        let result = CodeAssembler::projection::<Object, Object, Object, 0>(
            &raw mut (*this).base.base.base_code_assembler,
            clone_and_next_allocation_site,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_undefined(
                &raw mut (*this).base.base,
                result,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_645_VALUE.p() }),
            )),
            call_runtime,
            GotoHint::None,
        );
        CodeAssembler::return_(&raw mut (*this).base.base.base_code_assembler, result);
        bind_2!(this, call_runtime);
        let boilerplate_descriptor = Self::parameter::<ObjectBoilerplateDescription>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_7::BoilerplateDescriptor,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1353_VALUE.p() }),
        );
        let flags = Self::parameter::<Smi>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_7::Flags,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_594_VALUE.p() }),
        );
        let result = CodeAssembler::call_runtime_t_node::<
            FeedbackVector,
            TaggedIndex,
            ObjectBoilerplateDescription,
            Smi,
            Object,
        >(
            &raw mut (*this).base.base.base_code_assembler,
            FunctionId::CreateObjectLiteral,
            TNode::<Object>::from_t_node_context(context),
            feedback_vector,
            slot,
            boilerplate_descriptor,
            flags,
        );
        CodeAssembler::return_(&raw mut (*this).base.base.base_code_assembler, result);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SlowBoilerplateCloneAssembler::destroy(this as *mut SlowBoilerplateCloneAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        SlowBoilerplateCloneAssembler::construct(this as *mut SlowBoilerplateCloneAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_7,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for CreateObjectFromSlowBoilerplateAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateObjectFromSlowBoilerplateAssembler) {
        CreateObjectFromSlowBoilerplateAssembler::destroy(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn CreateArrayFromSlowBoilerplateHelper(state: *mut CodeAssemblerState) {
        rt::object!(assembler = CreateArrayFromSlowBoilerplateHelperAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"CreateArrayFromSlowBoilerplateHelper".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            2205,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base,
            builtin::CreateArrayFromSlowBoilerplateHelper,
        );
        CreateArrayFromSlowBoilerplateHelperAssembler::generate_create_array_from_slow_boilerplate_helper_impl(
            assembler,
        );
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateArrayFromSlowBoilerplateHelperAssembler {
    pub base: SlowBoilerplateCloneAssembler,
}

#[cfg(feature = "builtins")]
impl CreateArrayFromSlowBoilerplateHelperAssembler {
    pub unsafe fn generate_create_array_from_slow_boilerplate_helper_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            CreateFromSlowBoilerplateHelperDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_741_VALUE.p() }),
        );
        let allocation_site = Self::parameter::<AllocationSite>(
            this,
            CreateFromSlowBoilerplateHelperDescriptorParameterIndices::AllocationSite,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1338_VALUE.p() }),
        );
        let boilerplate = Self::parameter::<JSArray>(
            this,
            CreateFromSlowBoilerplateHelperDescriptorParameterIndices::Boilerplate,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1136_VALUE.p() }),
        );
        CodeStubAssembler::perform_stack_check(&raw mut (*this).base.base, context);
        let boilerplate_elements = CodeStubAssembler::load_elements(
            &raw mut (*this).base.base,
            TNode::<JSObject>::from_t_node_js_array(boilerplate),
        );
        let length =
            CodeStubAssembler::load_fixed_array_base_length_as_uint32(&raw mut (*this).base.base, boilerplate_elements);
        // If the array contains other arrays (either directly or inside objects),
        // the AllocationSite tree is stored as a list (AllocationSite::nested_site)
        // in pre-order. See AllocationSiteUsageContext.
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            current_allocation_site = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(&raw mut (*this).base.base.base_code_assembler)
        );
        TypedCodeAssemblerVariable::<Object>::assign(
            current_allocation_site,
            TNode::<Object>::from_t_node_allocation_site(allocation_site),
        );
        rt::object!(
            done = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*this).base.base.base_code_assembler,
                current_allocation_site as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            bailout = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*this).base.base.base_code_assembler,
                current_allocation_site as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::Deferred
            )
        );
        // Keep in sync with ArrayLiteralBoilerplateBuilder::is_fast_cloning_supported.
        // TODO(42204675): Detect this in advance when constructing the boilerplate.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::uint32_greater_than_or_equal(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<Word32T>::from_t_node_uint32_t(length),
                TNode::<Word32T>::from_t_node_uint32_t(CodeAssembler::uint32_constant(
                    &raw mut (*this).base.base.base_code_assembler,
                    ConstructorBuiltins::MAXIMUM_CLONED_SHALLOW_ARRAY_ELEMENTS as u32,
                )),
            )),
            bailout,
            GotoHint::None,
        );
        // First clone the array as if was a simple, shallow array:
        let array = CodeStubAssembler::clone_fast_js_array(
            &raw mut (*this).base.base,
            context,
            boilerplate,
            optional::<TNode<AllocationSite>>::from_v_ref(allocation_site),
            HoleConversionMode::DontConvert,
        );
        // Then fix up each element by cloning it (if it's an object or an array).
        let elements = CodeStubAssembler::load_elements(
            &raw mut (*this).base.base,
            TNode::<JSObject>::from_t_node_js_array(array),
        );
        // If the boilerplate array is COW, it won't contain objects or arrays.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                &raw mut (*this).base.base,
                TNode::<UnionHeapObject>::from_t_node_map(CodeStubAssembler::load_map(
                    &raw mut (*this).base.base,
                    TNode::<HeapObject>::from_t_node_fixed_array_base(elements),
                )),
                TNode::<UnionHeapObject>::from_t_node_map_read_only(CodeStubAssembler::fixed_cow_array_map_constant(
                    &raw mut (*this).base.base,
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1396_VALUE.p() }),
            )),
            done,
            GotoHint::None,
        );
        // If the elements kind is not between PACKED_ELEMENTS and HOLEY_ELEMENTS, it
        // cannot contain objects or arrays.
        let elements_kind = CodeStubAssembler::load_elements_kind(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::from_t_node_js_array(boilerplate),
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::uint32_greater_than(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<Word32T>::from_t_node_uint32_t(CodeAssembler::unsigned(
                    &raw mut (*this).base.base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_sub(
                        &raw mut (*this).base.base.base_code_assembler,
                        elements_kind,
                        CodeAssembler::int32_constant(
                            &raw mut (*this).base.base.base_code_assembler,
                            ElementsKind::PACKED_ELEMENTS as i32,
                        ),
                    )),
                )),
                TNode::<Word32T>::from_t_node_uint32_t(CodeAssembler::uint32_constant(
                    &raw mut (*this).base.base.base_code_assembler,
                    (ElementsKind::HOLEY_ELEMENTS as u32).wrapping_sub(ElementsKind::PACKED_ELEMENTS as u32),
                )),
            )),
            done,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<Word32T>::from_t_node_uint32_t(length),
                TNode::<Word32T>::from_t_node_uint32_t(CodeAssembler::uint32_constant(
                    &raw mut (*this).base.base.base_code_assembler,
                    0,
                )),
            )),
            done,
            GotoHint::None,
        );
        SlowBoilerplateCloneAssembler::clone_elements_of_fixed_array(
            this as *mut SlowBoilerplateCloneAssembler,
            elements,
            length,
            elements_kind,
            current_allocation_site,
            context,
            done,
            bailout,
        );
        bind_2!(this, done);
        CodeAssembler::return_with_value2(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_js_array(array),
            TypedCodeAssemblerVariable::<Object>::value(current_allocation_site),
        );
        bind_2!(this, bailout);
        CodeAssembler::return_with_value2(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                &raw mut (*this).base.base,
            )),
            TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                &raw mut (*this).base.base,
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SlowBoilerplateCloneAssembler::destroy(this as *mut SlowBoilerplateCloneAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        SlowBoilerplateCloneAssembler::construct(this as *mut SlowBoilerplateCloneAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: CreateFromSlowBoilerplateHelperDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for CreateArrayFromSlowBoilerplateHelperAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateArrayFromSlowBoilerplateHelperAssembler) {
        CreateArrayFromSlowBoilerplateHelperAssembler::destroy(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn CreateObjectFromSlowBoilerplateHelper(state: *mut CodeAssemblerState) {
        rt::object!(assembler = CreateObjectFromSlowBoilerplateHelperAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"CreateObjectFromSlowBoilerplateHelper".as_ptr(),
            c"../../src/builtins/builtins-array-gen.cc".as_ptr(),
            2266,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base,
            builtin::CreateObjectFromSlowBoilerplateHelper,
        );
        CreateObjectFromSlowBoilerplateHelperAssembler::generate_create_object_from_slow_boilerplate_helper_impl(
            assembler,
        );
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateObjectFromSlowBoilerplateHelperAssembler {
    pub base: SlowBoilerplateCloneAssembler,
}

#[cfg(feature = "builtins")]
impl CreateObjectFromSlowBoilerplateHelperAssembler {
    pub unsafe fn generate_create_object_from_slow_boilerplate_helper_impl(this: *mut Self) {
        let mut context = Self::parameter::<Context>(
            this,
            CreateFromSlowBoilerplateHelperDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1769_VALUE.p() }),
        );
        let allocation_site = Self::parameter::<AllocationSite>(
            this,
            CreateFromSlowBoilerplateHelperDescriptorParameterIndices::AllocationSite,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1834_VALUE.p() }),
        );
        let boilerplate = Self::parameter::<JSObject>(
            this,
            CreateFromSlowBoilerplateHelperDescriptorParameterIndices::Boilerplate,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1498_VALUE.p() }),
        );
        CodeStubAssembler::perform_stack_check(&raw mut (*this).base.base, context);
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            current_allocation_site = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(&raw mut (*this).base.base.base_code_assembler)
        );
        TypedCodeAssemblerVariable::<Object>::assign(
            current_allocation_site,
            TNode::<Object>::from_t_node_allocation_site(allocation_site),
        );
        rt::object!(
            bailout = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*this).base.base.base_code_assembler,
                current_allocation_site as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        // Keep in sync with ObjectLiteralBoilerplateBuilder::is_fast_cloning_supported.
        // The property count needs to be below
        // ConstructorBuiltins::MAXIMUM_CLONED_SHALLOW_OBJECT_PROPERTIES.
        // CreateShallowObjectLiteral already bails out if all properties don't fit
        // in-object, so we don't need to check the property count here.
        // TODO(42204675): Detect this in advance when constructing the boilerplate.
        let elements_kind = CodeStubAssembler::load_elements_kind(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::from_t_node_js_object(boilerplate),
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::int32_greater_than(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<Word32T>::from_t_node_int32_t(elements_kind),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base.base_code_assembler,
                    ElementsKind::LAST_FAST_ELEMENTS_KIND as i32,
                )),
            )),
            bailout,
            GotoHint::None,
        );
        let bailout_if_dictionary_properties_true = true;
        rt::object!(
            constructor_assembler = ConstructorBuiltinsAssembler::construct(CodeAssembler::state(
                &raw mut (*this).base.base.base_code_assembler
            ))
        );
        let mut object =
            <CodeAssemblerCheckedNode<HeapObject, true>>::to_js_object_t_node(&mut CodeAssembler::cast_t_node::<
                HeapObject,
            >(
                &raw mut (*this).base.base.base_code_assembler,
                ConstructorBuiltinsAssembler::create_shallow_object_literal_js_object(
                    constructor_assembler,
                    boilerplate,
                    bailout,
                    bailout_if_dictionary_properties_true,
                ),
                rt::EMPTY.as_ptr(),
            ));
        // Fix up the object properties and elements and consume the correct amount of
        // AllocationSites. To iterate the AllocationSites in the correct order, we
        // need to first iterate the in-object properties and then the elements.

        // Assert that there aren't any out of object properties (if there are, we
        // must have bailed out already):
        // In-object properties:
        let loop_body = GenerateCreateObjectFromSlowBoilerplateHelperImplClosure {
            this_: this,
            current_allocation_site,
            object: &raw mut object,
            context: &raw mut context,
            bailout,
        };
        let boilerplate_map = CodeStubAssembler::load_map(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::from_t_node_js_object(boilerplate),
        );
        let instance_size = CodeStubAssembler::times_tagged_size(
            &raw mut (*this).base.base,
            CodeStubAssembler::load_map_instance_size_in_words(&raw mut (*this).base.base, boilerplate_map),
        );
        let loop_vars = CodeAssemblerVariableList::with_list(
            initializer_list::of(&[current_allocation_site as *mut CodeAssemblerVariable]),
            CodeAssembler::zone(&raw const (*this).base.base.base_code_assembler),
        );
        {
            rt::temp!(t, function<*const __policy_storage, *mut TNode<IntPtrT>>);
            CodeStubAssembler::build_fast_loop_code_assembler_variable_list::<
                IntPtrT,
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(
                &raw mut (*this).base.base,
                &raw const loop_vars,
                CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base.base_code_assembler,
                    JSObject::HEADER_SIZE as isize,
                ),
                instance_size,
                {
                    function::<*const __policy_storage, *mut TNode<IntPtrT>>::construct::<
                        GenerateCreateObjectFromSlowBoilerplateHelperImplClosure,
                    >(t.p(), loop_body);
                    t.live()
                },
                TAGGED_SIZE,
                CodeStubAssembler::LOOP_UNROLLING,
                IndexAdvanceMode::Post,
            );
        }
        // Elements:
        {
            rt::object!(
                done_with_elements = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            let elements = CodeStubAssembler::load_elements(&raw mut (*this).base.base, object);
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_empty_fixed_array(
                    &raw mut (*this).base.base,
                    TNode::<Object>::from_t_node_fixed_array_base(elements),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1200_VALUE.p() }),
                )),
                done_with_elements,
                GotoHint::None,
            );
            // Object elements are never COW and never SMI_ELEMENTS etc.
            SlowBoilerplateCloneAssembler::clone_elements_of_fixed_array(
                this as *mut SlowBoilerplateCloneAssembler,
                elements,
                CodeStubAssembler::load_fixed_array_base_length_as_uint32(&raw mut (*this).base.base, elements),
                CodeStubAssembler::load_elements_kind(
                    &raw mut (*this).base.base,
                    TNode::<HeapObject>::from_t_node_js_object(object),
                ),
                current_allocation_site,
                context,
                done_with_elements,
                bailout,
            );
            bind_2!(this, done_with_elements);
        }
        CodeAssembler::return_with_value2(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_js_object(object),
            TypedCodeAssemblerVariable::<Object>::value(current_allocation_site),
        );
        bind_2!(this, bailout);
        // We can't solve this case by calling into runtime_create_object_literal,
        // since it's currently not suitable for creating a nested objects (e.g.,
        // doesn't return the next AllocationSite).
        CodeAssembler::return_with_value2(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                &raw mut (*this).base.base,
            )),
            TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                &raw mut (*this).base.base,
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SlowBoilerplateCloneAssembler::destroy(this as *mut SlowBoilerplateCloneAssembler);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateCreateObjectFromSlowBoilerplateHelperImplClosure {
    pub this_: *mut CreateObjectFromSlowBoilerplateHelperAssembler,
    pub current_allocation_site: *mut TypedCodeAssemblerVariable<Object>,
    pub object: *mut TNode<JSObject>,
    pub context: *mut TNode<Context>,
    pub bailout: *mut CodeAssemblerLabel,
}

#[cfg(feature = "builtins")]
impl GenerateCreateObjectFromSlowBoilerplateHelperImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, offset: TNode<IntPtrT>) {
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            clone = TypedCodeAssemblerVariable::<Object>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
                &raw mut (*(*this).this_).base.base.base_code_assembler
            )
        );
        rt::object!(
            cloned = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*(*this).this_).base.base.base_code_assembler,
                clone as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            done_with_field = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*(*this).this_).base.base.base_code_assembler,
                (*this).current_allocation_site as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let field = CodeStubAssembler::load_object_field_int_ptr_t(
            &raw mut (*(*this).this_).base.base,
            TNode::<HeapObject>::from_t_node_js_object(*(*this).object),
            offset,
        );
        SlowBoilerplateCloneAssembler::clone_if_object_or_array(
            (*this).this_ as *mut SlowBoilerplateCloneAssembler,
            field,
            clone,
            (*this).current_allocation_site,
            *(*this).context,
            cloned,
            done_with_field,
            (*this).bailout,
        );
        CodeStubAssembler::bind(&raw mut (*(*this).this_).base.base, cloned);
        CodeStubAssembler::store_object_field_int_ptr_t_object(
            &raw mut (*(*this).this_).base.base,
            TNode::<HeapObject>::from_t_node_js_object(*(*this).object),
            offset,
            TypedCodeAssemblerVariable::<Object>::value(clone),
        );
        CodeAssembler::goto(&raw mut (*(*this).this_).base.base.base_code_assembler, done_with_field);
        CodeStubAssembler::bind(&raw mut (*(*this).this_).base.base, done_with_field);
    }
}

#[cfg(feature = "builtins")]
impl CreateObjectFromSlowBoilerplateHelperAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        SlowBoilerplateCloneAssembler::construct(this as *mut SlowBoilerplateCloneAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: CreateFromSlowBoilerplateHelperDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for CreateObjectFromSlowBoilerplateHelperAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateObjectFromSlowBoilerplateHelperAssembler) {
        CreateObjectFromSlowBoilerplateHelperAssembler::destroy(this)
    }
}

#[cfg(feature = "builtins")]
rt::forward!(GenerateCreateObjectFromSlowBoilerplateHelperImplClosure as CallWithArgs<TNode<IntPtrT>, ()>: call(this: *const Self, offset: TNode<IntPtrT>) = Self::call);
