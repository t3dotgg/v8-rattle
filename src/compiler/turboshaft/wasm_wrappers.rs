// Copyright 2024 the V8 project authors. All rights reserved.
// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-wrappers-inl.h, src/compiler/turboshaft/wasm-wrappers.cc, src/compiler/turboshaft/wasm-wrappers.h

use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::optional;
use crate::opaque::{CanThrowTag, LazyDeoptOnThrowTag};
use crate::src::base::flags::{Flags, bitand_4};
use crate::src::base::logging::unreachable;
use crate::src::common::globals::StubCallMode;
use crate::src::handles::handles::{DirectHandle, Handle};
#[cfg(feature = "v8")]
use crate::builtin_definitions::builtin;
#[cfg(feature = "v8")]
use crate::src::base::strong_alias::StrongAlias;
#[cfg(feature = "v8")]
use crate::src::builtins::builtins::{Builtin, Builtins};
#[cfg(feature = "v8")]
use crate::src::codegen::interface_descriptors;
#[cfg(feature = "v8")]
use crate::src::codegen::interface_descriptors::CallInterfaceDescriptor;
#[cfg(feature = "v8")]
use crate::src::codegen::source_position::SourcePosition;
#[cfg(feature = "v8")]
use crate::src::compiler::js_operator::JSWasmCallParameters;
#[cfg(feature = "v8")]
use crate::src::compiler::linkage::{CallDescriptor, CallDescriptorFlag, Linkage};
#[cfg(feature = "v8")]
use crate::src::compiler::operator::OperatorProperty;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::assembler::{
    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer, AssemblerOpInterface, AssemblerWasmInJSInliningReducer,
    GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer, GraphEmitterWasmInJSInliningReducer, ReducerBase,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::graph::Graph;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::{
    Any, EagerFrameState, None_, OpIndex, OptionalV, UntaggedUnion, UntaggedUnionWord64, V, VNumber, WordWithBits,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::{OpEffects, TSCallDescriptor};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::phase::PipelineData;
#[cfg(feature = "v8")]
use crate::src::compiler::wasm_call_descriptors::WasmCallDescriptors;
#[cfg(feature = "v8")]
use crate::src::copies::compiler::turboshaft::wasm_wrappers::{
    WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure,
    WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure_2,
};
#[cfg(feature = "v8")]
use crate::src::gen_::intl_wasm::interface_descriptors::{New, WasmAllocateJSArrayDescriptor};
#[cfg(feature = "v8")]
use crate::src::objects::code_kind::CodeKind;
#[cfg(feature = "v8")]
use crate::src::objects::heap_number::HeapNumber;
#[cfg(feature = "v8")]
use crate::src::objects::js_array::JSArray;
#[cfg(feature = "v8")]
use crate::src::objects::js_objects::JSReceiver;
#[cfg(feature = "v8")]
use crate::src::objects::objects::Object;
#[cfg(feature = "v8")]
use crate::src::objects::shared_function_info::SharedFunctionInfo;
#[cfg(feature = "v8")]
use crate::src::objects::smi::Smi;
#[cfg(feature = "v8")]
use crate::src::objects::union::Union;
#[cfg(feature = "v8")]
use crate::src::wasm::module_instantiate::{ImportCallKind, WrapperCompilationInfo};
#[cfg(feature = "v8")]
use crate::src::wasm::turboshaft_graph_interface::{GetTargetForBuiltinCall, WasmGraphBuilderBase};
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::CanonicalSig;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_manager::NativeModule;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_engine::{WasmEngine, get_wasm_engine};
#[cfg(feature = "v8")]
use crate::src::zone::zone::Zone;

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmInlinedFunctionData {
    pub native_module: *mut NativeModule,
    pub function_index: u32,
    pub js_caller_frame_state: V<EagerFrameState>,
    pub shared_fct_info: Handle<SharedFunctionInfo>,
    pub call_pos: SourcePosition,
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBodyInliningResult {
    pub success: bool,
    pub result: OptionalV<Any>,
}

#[cfg(feature = "v8")]
impl WasmBodyInliningResult {
    #[inline]
    pub unsafe fn new() -> Self { Self { success: false, result: OptionalV::<Any>::nullopt() } }

    #[inline]
    pub unsafe fn failed() -> Self { Self { success: false, result: OptionalV::<Any>::nullopt() } }
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmWrapperTSGraphBuilder<Assembler> {
    pub base: WasmGraphBuilderBase<Assembler>,
    pub is_inlining_into_js: bool,
    pub sig: *const CanonicalSig,
    pub inlined_function_data: optional<WasmInlinedFunctionData>,
}

#[cfg(feature = "v8")]
impl<Assembler: Copy> WasmWrapperTSGraphBuilder<Assembler> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        zone: *mut Zone,
        assembler: *mut Assembler,
        sig: *const CanonicalSig,
        is_inlining_into_js: bool,
        inlined_function_data: optional<WasmInlinedFunctionData>,
    ) {
        *(this as *mut WasmGraphBuilderBase<Assembler>) = WasmGraphBuilderBase::<Assembler>::new(zone, assembler);
        (*this).is_inlining_into_js = is_inlining_into_js;
        (*this).sig = sig;
        (*this).inlined_function_data = inlined_function_data;
    }

    #[inline]
    pub unsafe fn get_target_for_builtin_call(this: *mut Self, builtin: Builtin) -> V<WordWithBits<64>>
    where
        WasmGraphBuilderBase<Assembler>: GetTargetForBuiltinCall,
    {
        <WasmGraphBuilderBase<Assembler> as GetTargetForBuiltinCall>::get_target_for_builtin_call(
            this as *mut WasmGraphBuilderBase<Assembler>,
            builtin,
            StubCallMode::CallBuiltinPointer,
        )
    }

    /// Generate a call to the AllocateJSArray builtin.
    #[inline]
    pub unsafe fn build_call_allocate_js_array(this: *mut Self, array_length: VNumber, context: V<Object>) -> V<JSArray>
    where
        Self: CallBuiltin<Union<Smi, HeapNumber>, Object, WasmAllocateJSArrayDescriptor, VNumber, V<Object>>,
    {
        // Since we don't check that args will fit in an array,
        // we make sure this is true based on statically known limits.
        V::from_op_index(<Self as CallBuiltin<
            Union<Smi, HeapNumber>,
            Object,
            WasmAllocateJSArrayDescriptor,
            VNumber,
            V<Object>,
        >>::call_builtin(
            this,
            builtin::WasmAllocateJSArray,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Eliminatable),
            array_length,
            context,
        ))
    }

    #[inline]
    pub unsafe fn get_bigint_to_i64_call_descriptor(this: *mut Self, needs_frame_state: bool) -> *mut CallDescriptor {
        WasmCallDescriptors::get_bigint_to_i64_descriptor(
            WasmEngine::call_descriptors(get_wasm_engine()),
            needs_frame_state,
        )
    }
}

#[cfg(feature = "v8")]
impl WasmWrapperTSGraphBuilder<AssemblerWasmInJSInliningReducer> {
    #[inline]
    pub unsafe fn call_builtin<T: Copy, U: Copy, Descriptor: Copy>(
        this: *mut Self,
        name: Builtin,
        properties: Flags<OperatorProperty, u8>,
        args: V<T>,
        args_4: V<U>,
    ) -> OpIndex
    where
        Descriptor: New,
    {
        let call_descriptor = Linkage::get_stub_call_descriptor(
            AssemblerWasmInJSInliningReducer::graph_zone(
                WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                ),
            ),
            &<Descriptor as New>::new() as *const Descriptor as *const CallInterfaceDescriptor,
            0,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            properties,
            StubCallMode::CallBuiltinPointer,
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if bitand_4::<OperatorProperty, u8>(properties, OperatorProperty::NoThrow).to_u8() != 0 {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            };
        let ts_call_descriptor = TSCallDescriptor::create(
            call_descriptor,
            can_throw,
            StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false),
            AssemblerWasmInJSInliningReducer::graph_zone(
                WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                ),
            ),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let call_target = Self::get_target_for_builtin_call(this, name);
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::call::<UntaggedUnion<Any, None_>>(
            &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
            V::<UntaggedUnionWord64>::from_v_word64_word_with_bits(call_target),
            initializer_list::<OpIndex> {
                __begin: &[args.base, args_4.base] as *const [OpIndex; 2] as *const OpIndex,
                __size: 2,
            },
            ts_call_descriptor,
            OpEffects::new().can_call_anything(),
        )
        .base
    }

    #[inline]
    pub unsafe fn call_builtin_op_index<Descriptor: Copy>(
        this: *mut Self,
        name: Builtin,
        properties: Flags<OperatorProperty, u8>,
        args: OpIndex,
    ) -> OpIndex
    where
        Descriptor: interface_descriptors::New,
    {
        let call_descriptor = Linkage::get_stub_call_descriptor(
            AssemblerWasmInJSInliningReducer::graph_zone(
                WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                ),
            ),
            &<Descriptor as interface_descriptors::New>::new() as *const Descriptor as *const CallInterfaceDescriptor,
            0,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            properties,
            StubCallMode::CallBuiltinPointer,
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if bitand_4::<OperatorProperty, u8>(properties, OperatorProperty::NoThrow).to_u8() != 0 {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            };
        let ts_call_descriptor = TSCallDescriptor::create(
            call_descriptor,
            can_throw,
            StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false),
            AssemblerWasmInJSInliningReducer::graph_zone(
                WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                ),
            ),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let call_target = Self::get_target_for_builtin_call(this, name);
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::call::<UntaggedUnion<Any, None_>>(
            &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
            V::<UntaggedUnionWord64>::from_v_word64_word_with_bits(call_target),
            initializer_list::<OpIndex> { __begin: &[args] as *const [OpIndex; 1] as *const OpIndex, __size: 1 },
            ts_call_descriptor,
            OpEffects::new().can_call_anything(),
        )
        .base
    }
}

#[cfg(feature = "v8")]
impl WasmWrapperTSGraphBuilder<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer> {
    #[inline]
    pub unsafe fn call_builtin_operator_property<T: Copy, U: Copy, Descriptor: Copy>(
        this: *mut Self,
        name: Builtin,
        properties: Flags<OperatorProperty, u8>,
        args: V<T>,
        args_4: V<U>,
    ) -> OpIndex
    where
        Descriptor: New,
    {
        let call_descriptor = Linkage::get_stub_call_descriptor(
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            &<Descriptor as New>::new() as *const Descriptor as *const CallInterfaceDescriptor,
            0,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            properties,
            StubCallMode::CallBuiltinPointer,
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if bitand_4::<OperatorProperty, u8>(properties, OperatorProperty::NoThrow).to_u8() != 0 {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            };
        let ts_call_descriptor = TSCallDescriptor::create(
            call_descriptor,
            can_throw,
            StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false),
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let call_target = Self::get_target_for_builtin_call(this, name);
        AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::call::<
            UntaggedUnion<Any, None_>,
        >(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            V::<UntaggedUnionWord64>::from_v_word64_word_with_bits(call_target),
            initializer_list::<OpIndex> {
                __begin: &[args.base, args_4.base] as *const [OpIndex; 2] as *const OpIndex,
                __size: 2,
            },
            ts_call_descriptor,
            OpEffects::new().can_call_anything(),
        )
        .base
    }

    #[inline]
    pub unsafe fn call_builtin_op_index<Descriptor: Copy>(
        this: *mut Self,
        name: Builtin,
        properties: Flags<OperatorProperty, u8>,
        args: OpIndex,
    ) -> OpIndex
    where
        Descriptor: interface_descriptors::New,
    {
        let call_descriptor = Linkage::get_stub_call_descriptor(
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            &<Descriptor as interface_descriptors::New>::new() as *const Descriptor as *const CallInterfaceDescriptor,
            0,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            properties,
            StubCallMode::CallBuiltinPointer,
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if bitand_4::<OperatorProperty, u8>(properties, OperatorProperty::NoThrow).to_u8() != 0 {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            };
        let ts_call_descriptor = TSCallDescriptor::create(
            call_descriptor,
            can_throw,
            StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false),
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let call_target = Self::get_target_for_builtin_call(this, name);
        AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::call::<
            UntaggedUnion<Any, None_>,
        >(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            V::<UntaggedUnionWord64>::from_v_word64_word_with_bits(call_target),
            initializer_list::<OpIndex> { __begin: &[args] as *const [OpIndex; 1] as *const OpIndex, __size: 1 },
            ts_call_descriptor,
            OpEffects::new().can_call_anything(),
        )
        .base
    }
}

#[cfg(feature = "v8")]
pub trait CallBuiltin<T, U, Descriptor, Args0, Args1>: Sized {
    unsafe fn call_builtin(
        this: *mut Self,
        name: Builtin,
        properties: Flags<OperatorProperty, u8>,
        args: Args0,
        args_4: Args1,
    ) -> OpIndex;
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, Descriptor: Copy> CallBuiltin<T, U, Descriptor, V<T>, V<U>>
    for WasmWrapperTSGraphBuilder<AssemblerWasmInJSInliningReducer>
where
    Descriptor: New,
{
    #[inline(always)]
    unsafe fn call_builtin(
        this: *mut Self,
        name: Builtin,
        properties: Flags<OperatorProperty, u8>,
        args: V<T>,
        args_4: V<U>,
    ) -> OpIndex {
        WasmWrapperTSGraphBuilder::<AssemblerWasmInJSInliningReducer>::call_builtin::<T, U, Descriptor>(
            this, name, properties, args, args_4,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, Descriptor: Copy> CallBuiltin<T, U, Descriptor, V<T>, V<U>>
    for WasmWrapperTSGraphBuilder<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>
where
    Descriptor: New,
{
    #[inline(always)]
    unsafe fn call_builtin(
        this: *mut Self,
        name: Builtin,
        properties: Flags<OperatorProperty, u8>,
        args: V<T>,
        args_4: V<U>,
    ) -> OpIndex {
        WasmWrapperTSGraphBuilder::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::call_builtin_operator_property::<T, U, Descriptor>(this, name, properties, args, args_4)
    }
}

pub trait Call<T, U>: Sized {
    unsafe fn call(this: *const Self, index: T, offset: U);
}

#[cfg(feature = "v8")]
impl Call<usize, i32> for WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, index: usize, offset: i32) {
        WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure::call(this, index, offset)
    }
}

#[cfg(feature = "v8")]
impl Call<usize, i32> for WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, index: usize, offset: i32) {
        WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure_2::call(this, index, offset)
    }
}

#[cfg(feature = "v8")]
pub unsafe fn get_builtin_call_descriptor(name: Builtin, zone: *mut Zone) -> *const TSCallDescriptor {
    let interface_descriptor = Builtins::CallInterfaceDescriptorFor(name);
    let call_desc = Linkage::get_stub_call_descriptor(
        /* zone */ zone,
        /* descriptor */ &raw const interface_descriptor,
        /* stack parameter count */ interface_descriptor.get_stack_parameter_count(),
        <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(/* flags */ CallDescriptorFlag::NoFlags),
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(
            /* properties */ OperatorProperty::NoProperties,
        ),
        StubCallMode::CallBuiltinPointer,
    ); // stub call mode
    TSCallDescriptor::create(
        call_desc,
        StrongAlias::<CanThrowTag, bool>::from_move(false),
        StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false),
        zone,
        std::ptr::null::<JSWasmCallParameters>(),
    )
}

#[cfg(feature = "v8")]
pub unsafe fn build_wasm_wrapper(
    data: *mut PipelineData,
    graph: *mut Graph,
    sig: *const CanonicalSig,
    wrapper_info: WrapperCompilationInfo,
    callable: DirectHandle<JSReceiver>,
) {
    rt::object!(zone = Zone::construct(PipelineData::allocator(data), c"BuildWasmWrapper".as_ptr()));
    rt::object!(
        assembler = AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::construct(data, graph, graph, zone)
    );
    rt::local!(
        builder = WasmWrapperTSGraphBuilder::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::construct(
            zone,
            assembler,
            sig,
            /* is_inlining_into_js */ false,
            optional::<WasmInlinedFunctionData>::new()
        )
    );
    match wrapper_info.code_kind {
        CodeKind::JS_TO_WASM_FUNCTION => {
            WasmWrapperTSGraphBuilder::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::build_js_to_wasm_wrapper(builder);
        }
        CodeKind::WASM_TO_JS_FUNCTION => {
            if matches!(wrapper_info.import_kind, ImportCallKind::WasmToJSFastApi) {
                WasmWrapperTSGraphBuilder::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::build_js_fast_api_call_wrapper(builder, callable);
                return;
            }
            WasmWrapperTSGraphBuilder::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::build_wasm_to_js_wrapper(builder, wrapper_info.import_kind, wrapper_info.expected_arity, wrapper_info.suspend);
        }
        CodeKind::WASM_TO_CAPI_FUNCTION => {
            WasmWrapperTSGraphBuilder::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::build_capi_call_wrapper(builder);
        }
        CodeKind::C_WASM_ENTRY => {
            WasmWrapperTSGraphBuilder::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::build_c_wasm_entry_wrapper(builder);
        }
        CodeKind::WASM_STACK_ENTRY => {
            WasmWrapperTSGraphBuilder::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::build_wasm_stack_entry_wrapper(builder);
        }
        _ => {
            unreachable!();
        }
    }
}
