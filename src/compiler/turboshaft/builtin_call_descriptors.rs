// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/builtin-call-descriptors.h

use crate::builtin_definitions::builtin;
use crate::opaque::{CanThrowTag, LazyDeoptOnThrowTag};
use crate::src::base::flags::{Flags, bitand_4};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::common::globals::StubCallMode;
use crate::src::compiler::js_operator::JSWasmCallParameters;
use crate::src::compiler::linkage::{CallDescriptorFlag, Linkage};
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::turboshaft::call_descriptors_util::{IndexTag, IndexTag0};
use crate::src::compiler::turboshaft::index::{FloatWithBits, OpIndex, V, VNumber, VStringUndefined, WordWithBits};
use crate::src::compiler::turboshaft::operations::{EffectDimensions, OpEffects, TSCallDescriptor};
use crate::src::objects::contexts::Context;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::hash_table::EphemeronHashTable;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::turbofan_types::TurbofanType;
use crate::src::objects::union::{UnionHeapNumberString, UnionStringBigInt};
use crate::src::wasm::wasm_objects::WasmTrustedInstanceData;
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinDescriptor<Derived> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Derived>,
}

impl BuiltinDescriptor<BuiltinAdd> {
    #[inline]
    pub unsafe fn create_builtin_add(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(BuiltinAdd::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if BuiltinAdd::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            BuiltinAdd::PROPERTIES,
            call_mode,
        );
        let can_throw = bitand_4::<OperatorProperty, u8>(BuiltinAdd::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinDescriptor<BitwiseAnd> {
    #[inline]
    pub unsafe fn create_bitwise_and(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(BitwiseAnd::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if BitwiseAnd::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            BitwiseAnd::PROPERTIES,
            call_mode,
        );
        let can_throw = bitand_4::<OperatorProperty, u8>(BitwiseAnd::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinDescriptor<BitwiseNot> {
    #[inline]
    pub unsafe fn create_bitwise_not(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(BitwiseNot::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if BitwiseNot::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            BitwiseNot::PROPERTIES,
            call_mode,
        );
        let can_throw = bitand_4::<OperatorProperty, u8>(BitwiseNot::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinDescriptor<BitwiseOr> {
    #[inline]
    pub unsafe fn create_bitwise_or(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(BitwiseOr::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if BitwiseOr::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            BitwiseOr::PROPERTIES,
            call_mode,
        );
        let can_throw = bitand_4::<OperatorProperty, u8>(BitwiseOr::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinDescriptor<BitwiseXor> {
    #[inline]
    pub unsafe fn create_bitwise_xor(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(BitwiseXor::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if BitwiseXor::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            BitwiseXor::PROPERTIES,
            call_mode,
        );
        let can_throw = bitand_4::<OperatorProperty, u8>(BitwiseXor::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinDescriptor<BuiltinCheckMaglevType> {
    #[inline]
    pub unsafe fn create_check_maglev_type(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(BuiltinCheckMaglevType::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if BuiltinCheckMaglevType::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            BuiltinCheckMaglevType::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(BuiltinCheckMaglevType::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinDescriptor<CheckTurbofanType> {
    #[inline]
    pub unsafe fn create_check_turbofan_type(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(CheckTurbofanType::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if CheckTurbofanType::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            CheckTurbofanType::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(CheckTurbofanType::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinDescriptor<CopyFastSmiOrObjectElements> {
    #[inline]
    pub unsafe fn create_copy_fast_smi_or_object_elements(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(CopyFastSmiOrObjectElements::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if CopyFastSmiOrObjectElements::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            CopyFastSmiOrObjectElements::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(CopyFastSmiOrObjectElements::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl<const N: i32> BuiltinDescriptor<BuiltinCreateFunctionContext<N>> {
    #[inline]
    pub unsafe fn create_stub_call_mode<const M: i32>(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(M);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if CREATE_FUNCTION_CONTEXT_CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            CREATE_FUNCTION_CONTEXT_PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(CREATE_FUNCTION_CONTEXT_PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinDescriptor<BuiltinDecrement> {
    #[inline]
    pub unsafe fn create_builtin_decrement(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(BuiltinDecrement::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if BuiltinDecrement::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            BuiltinDecrement::PROPERTIES,
            call_mode,
        );
        let can_throw = bitand_4::<OperatorProperty, u8>(BuiltinDecrement::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinDescriptor<DetachContextCell> {
    #[inline]
    pub unsafe fn create_detach_context_cell(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(DetachContextCell::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if DetachContextCell::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            DetachContextCell::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(DetachContextCell::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinDescriptor<BuiltinDivide> {
    #[inline]
    pub unsafe fn create_builtin_divide(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(BuiltinDivide::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if BuiltinDivide::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            BuiltinDivide::PROPERTIES,
            call_mode,
        );
        let can_throw = bitand_4::<OperatorProperty, u8>(BuiltinDivide::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinDescriptor<BuiltinEqual> {
    #[inline]
    pub unsafe fn create_builtin_equal(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(BuiltinEqual::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if BuiltinEqual::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            BuiltinEqual::PROPERTIES,
            call_mode,
        );
        let can_throw = bitand_4::<OperatorProperty, u8>(BuiltinEqual::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinDescriptor<BuiltinExponentiate> {
    #[inline]
    pub unsafe fn create_builtin_exponentiate(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(BuiltinExponentiate::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if BuiltinExponentiate::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            BuiltinExponentiate::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(BuiltinExponentiate::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinDescriptor<FastNewClosure> {
    #[inline]
    pub unsafe fn create_fast_new_closure(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(FastNewClosure::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if FastNewClosure::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            FastNewClosure::PROPERTIES,
            call_mode,
        );
        let can_throw = bitand_4::<OperatorProperty, u8>(FastNewClosure::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl<const N: i32> BuiltinDescriptor<FindOrderedHashEntry<N>> {
    #[inline]
    pub unsafe fn create_stub_call_mode_2<const M: i32>(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(M);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            FIND_ORDERED_HASH_ENTRY_PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(FIND_ORDERED_HASH_ENTRY_PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinDescriptor<BuiltinFloat64ToString> {
    #[inline]
    pub unsafe fn create_float64_to_string(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(BuiltinFloat64ToString::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if BuiltinFloat64ToString::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            BuiltinFloat64ToString::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(BuiltinFloat64ToString::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinDescriptor<GreaterThan> {
    #[inline]
    pub unsafe fn create_greater_than(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(GreaterThan::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if GreaterThan::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            GreaterThan::PROPERTIES,
            call_mode,
        );
        let can_throw = bitand_4::<OperatorProperty, u8>(GreaterThan::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinDescriptor<GreaterThanOrEqual> {
    #[inline]
    pub unsafe fn create_greater_than_or_equal(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(GreaterThanOrEqual::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if GreaterThanOrEqual::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            GreaterThanOrEqual::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(GreaterThanOrEqual::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl<const N: i32> BuiltinDescriptor<GrowFastElements<N>> {
    #[inline]
    pub unsafe fn create_stub_call_mode_3<const M: i32>(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(M);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if GROW_FAST_ELEMENTS_CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            GROW_FAST_ELEMENTS_PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(GROW_FAST_ELEMENTS_PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinDescriptor<BuiltinIncrement> {
    #[inline]
    pub unsafe fn create_builtin_increment(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(BuiltinIncrement::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if BuiltinIncrement::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            BuiltinIncrement::PROPERTIES,
            call_mode,
        );
        let can_throw = bitand_4::<OperatorProperty, u8>(BuiltinIncrement::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinDescriptor<BuiltinInt32ToString> {
    #[inline]
    pub unsafe fn create_int32_to_string(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(BuiltinInt32ToString::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if BuiltinInt32ToString::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            BuiltinInt32ToString::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(BuiltinInt32ToString::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinDescriptor<LessThan> {
    #[inline]
    pub unsafe fn create_less_than(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(LessThan::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if LessThan::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            LessThan::PROPERTIES,
            call_mode,
        );
        let can_throw = bitand_4::<OperatorProperty, u8>(LessThan::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinDescriptor<LessThanOrEqual> {
    #[inline]
    pub unsafe fn create_less_than_or_equal(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(LessThanOrEqual::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if LessThanOrEqual::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            LessThanOrEqual::PROPERTIES,
            call_mode,
        );
        let can_throw = bitand_4::<OperatorProperty, u8>(LessThanOrEqual::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinDescriptor<BuiltinLoadIC> {
    #[inline]
    pub unsafe fn create_load_ic(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(BuiltinLoadIC::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if BuiltinLoadIC::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            BuiltinLoadIC::PROPERTIES,
            call_mode,
        );
        let can_throw = bitand_4::<OperatorProperty, u8>(BuiltinLoadIC::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinDescriptor<LoadSuperIC> {
    #[inline]
    pub unsafe fn create_load_super_ic(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(LoadSuperIC::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if LoadSuperIC::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            LoadSuperIC::PROPERTIES,
            call_mode,
        );
        let can_throw = bitand_4::<OperatorProperty, u8>(LoadSuperIC::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinDescriptor<BuiltinModulus> {
    #[inline]
    pub unsafe fn create_builtin_modulus(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(BuiltinModulus::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if BuiltinModulus::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            BuiltinModulus::PROPERTIES,
            call_mode,
        );
        let can_throw = bitand_4::<OperatorProperty, u8>(BuiltinModulus::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinDescriptor<BuiltinMultiply> {
    #[inline]
    pub unsafe fn create_builtin_multiply(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(BuiltinMultiply::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if BuiltinMultiply::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            BuiltinMultiply::PROPERTIES,
            call_mode,
        );
        let can_throw = bitand_4::<OperatorProperty, u8>(BuiltinMultiply::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinDescriptor<BuiltinNegate> {
    #[inline]
    pub unsafe fn create_builtin_negate(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(BuiltinNegate::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if BuiltinNegate::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            BuiltinNegate::PROPERTIES,
            call_mode,
        );
        let can_throw = bitand_4::<OperatorProperty, u8>(BuiltinNegate::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl<const N: i32> BuiltinDescriptor<NewArgumentsElements<N>> {
    #[inline]
    pub unsafe fn create<const M: i32>(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(M);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if NEW_ARGUMENTS_ELEMENTS_CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            NEW_ARGUMENTS_ELEMENTS_PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(NEW_ARGUMENTS_ELEMENTS_PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinDescriptor<BuiltinNumberToString> {
    #[inline]
    pub unsafe fn create_number_to_string(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(BuiltinNumberToString::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if BuiltinNumberToString::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            BuiltinNumberToString::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(BuiltinNumberToString::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinDescriptor<PlainPrimitiveToNumber> {
    #[inline]
    pub unsafe fn create_plain_primitive_to_number(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(PlainPrimitiveToNumber::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if PlainPrimitiveToNumber::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            PlainPrimitiveToNumber::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(PlainPrimitiveToNumber::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinDescriptor<SameValue> {
    #[inline]
    pub unsafe fn create_same_value(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(SameValue::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if SameValue::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            SameValue::PROPERTIES,
            call_mode,
        );
        let can_throw = bitand_4::<OperatorProperty, u8>(SameValue::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinDescriptor<SameValueNumbersOnly> {
    #[inline]
    pub unsafe fn create_same_value_numbers_only(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(SameValueNumbersOnly::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if SameValueNumbersOnly::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            SameValueNumbersOnly::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(SameValueNumbersOnly::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinDescriptor<ShiftLeft> {
    #[inline]
    pub unsafe fn create_shift_left(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(ShiftLeft::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if ShiftLeft::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            ShiftLeft::PROPERTIES,
            call_mode,
        );
        let can_throw = bitand_4::<OperatorProperty, u8>(ShiftLeft::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinDescriptor<BuiltinShiftRight> {
    #[inline]
    pub unsafe fn create_shift_right(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(BuiltinShiftRight::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if BuiltinShiftRight::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            BuiltinShiftRight::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(BuiltinShiftRight::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinDescriptor<ShiftRightLogical> {
    #[inline]
    pub unsafe fn create_shift_right_logical(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(ShiftRightLogical::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if ShiftRightLogical::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            ShiftRightLogical::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(ShiftRightLogical::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinDescriptor<BuiltinSmiToString> {
    #[inline]
    pub unsafe fn create_smi_to_string(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(BuiltinSmiToString::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if BuiltinSmiToString::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            BuiltinSmiToString::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(BuiltinSmiToString::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinDescriptor<StrictEqual> {
    #[inline]
    pub unsafe fn create_strict_equal(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(StrictEqual::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if StrictEqual::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            StrictEqual::PROPERTIES,
            call_mode,
        );
        let can_throw = bitand_4::<OperatorProperty, u8>(StrictEqual::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinDescriptor<StringAddNoMapCheck> {
    #[inline]
    pub unsafe fn create_string_add_no_map_check(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(StringAddNoMapCheck::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if StringAddNoMapCheck::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            StringAddNoMapCheck::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(StringAddNoMapCheck::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl<const N: i32> BuiltinDescriptor<BuiltinStringComparison<N>> {
    #[inline]
    pub unsafe fn create_stub_call_mode_4<const M: i32>(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(M);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if STRING_COMPARISON_CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            STRING_COMPARISON_PROPERTIES,
            call_mode,
        );
        let can_throw = bitand_4::<OperatorProperty, u8>(STRING_COMPARISON_PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinDescriptor<BuiltinStringEqual> {
    #[inline]
    pub unsafe fn create_string_equal(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(BuiltinStringEqual::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if BuiltinStringEqual::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            BuiltinStringEqual::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(BuiltinStringEqual::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinDescriptor<StringFastLocaleCompare> {
    #[inline]
    pub unsafe fn create_string_fast_locale_compare(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(StringFastLocaleCompare::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if StringFastLocaleCompare::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            StringFastLocaleCompare::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(StringFastLocaleCompare::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinDescriptor<StringFromCodePointAt> {
    #[inline]
    pub unsafe fn create_string_from_code_point_at(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(StringFromCodePointAt::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if StringFromCodePointAt::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            StringFromCodePointAt::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(StringFromCodePointAt::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinDescriptor<BuiltinStringIndexOf> {
    #[inline]
    pub unsafe fn create_string_index_of(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(BuiltinStringIndexOf::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if BuiltinStringIndexOf::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            BuiltinStringIndexOf::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(BuiltinStringIndexOf::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinDescriptor<BuiltinStringSubstring> {
    #[inline]
    pub unsafe fn create_string_substring(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(BuiltinStringSubstring::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if BuiltinStringSubstring::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            BuiltinStringSubstring::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(BuiltinStringSubstring::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinDescriptor<StringToLowerCaseIntl> {
    #[inline]
    pub unsafe fn create_string_to_lower_case_intl(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(StringToLowerCaseIntl::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if StringToLowerCaseIntl::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            StringToLowerCaseIntl::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(StringToLowerCaseIntl::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinDescriptor<StringToNumber> {
    #[inline]
    pub unsafe fn create_string_to_number(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(StringToNumber::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if StringToNumber::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            StringToNumber::PROPERTIES,
            call_mode,
        );
        let can_throw = bitand_4::<OperatorProperty, u8>(StringToNumber::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinDescriptor<BuiltinSubtract> {
    #[inline]
    pub unsafe fn create_builtin_subtract(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(BuiltinSubtract::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if BuiltinSubtract::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            BuiltinSubtract::PROPERTIES,
            call_mode,
        );
        let can_throw = bitand_4::<OperatorProperty, u8>(BuiltinSubtract::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinDescriptor<BuiltinToBoolean> {
    #[inline]
    pub unsafe fn create_to_boolean(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(BuiltinToBoolean::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if BuiltinToBoolean::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            BuiltinToBoolean::PROPERTIES,
            call_mode,
        );
        let can_throw = bitand_4::<OperatorProperty, u8>(BuiltinToBoolean::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinDescriptor<ToNumber> {
    #[inline]
    pub unsafe fn create_to_number(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(ToNumber::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if ToNumber::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            ToNumber::PROPERTIES,
            call_mode,
        );
        let can_throw = bitand_4::<OperatorProperty, u8>(ToNumber::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinDescriptor<ToNumeric> {
    #[inline]
    pub unsafe fn create_to_numeric(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(ToNumeric::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if ToNumeric::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            ToNumeric::PROPERTIES,
            call_mode,
        );
        let can_throw = bitand_4::<OperatorProperty, u8>(ToNumeric::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinDescriptor<BuiltinToObject> {
    #[inline]
    pub unsafe fn create_to_object(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(BuiltinToObject::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if BuiltinToObject::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            BuiltinToObject::PROPERTIES,
            call_mode,
        );
        let can_throw = bitand_4::<OperatorProperty, u8>(BuiltinToObject::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinDescriptor<BuiltinToString> {
    #[inline]
    pub unsafe fn create_to_string(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(BuiltinToString::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if BuiltinToString::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            BuiltinToString::PROPERTIES,
            call_mode,
        );
        let can_throw = bitand_4::<OperatorProperty, u8>(BuiltinToString::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinDescriptor<BuiltinTypeof> {
    #[inline]
    pub unsafe fn create_builtin_typeof(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(BuiltinTypeof::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if BuiltinTypeof::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            BuiltinTypeof::PROPERTIES,
            call_mode,
        );
        let can_throw = bitand_4::<OperatorProperty, u8>(BuiltinTypeof::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinDescriptor<WasmRefFunc> {
    #[inline]
    pub unsafe fn create_wasm_ref_func(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmRefFunc::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmRefFunc::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmRefFunc::PROPERTIES,
            call_mode,
        );
        let can_throw = bitand_4::<OperatorProperty, u8>(WasmRefFunc::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinDescriptor<WasmTypeAssertionFailed> {
    #[inline]
    pub unsafe fn create_wasm_type_assertion_failed(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmTypeAssertionFailed::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmTypeAssertionFailed::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmTypeAssertionFailed::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(WasmTypeAssertionFailed::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinDescriptor<WeakMapLookupHashIndex> {
    #[inline]
    pub unsafe fn create_weak_map_lookup_hash_index(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WeakMapLookupHashIndex::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WeakMapLookupHashIndex::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WeakMapLookupHashIndex::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(WeakMapLookupHashIndex::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckTurbofanType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckTurbofanTypeArguments {
    pub value: V<Object>,
    pub expected_type: V<TurbofanType>,
    pub node_id: V<Smi>,
}

impl CheckTurbofanTypeArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).value, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_turbofan_type(this, (*this).expected_type, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_turbofan_type(
        this: *const Self,
        arg: V<TurbofanType>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
        Self::collect_arguments_3(this, args, false, IndexTag::<2> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_3(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<2>,
    ) {
        Self::collect_arguments_impl_smi(this, (*this).node_id, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_smi(
        this: *const Self,
        arg: V<Smi>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<2>,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}

impl CheckTurbofanType {
    pub const FUNCTION: Builtin = builtin::CheckTurbofanType;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: 96, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 3 },
        consumes: EffectDimensions { bits: 76 },
        bits: 4,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCheckMaglevType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckMaglevTypeArguments {
    pub object: V<Object>,
    pub type_: V<Smi>,
}

impl CheckMaglevTypeArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).object, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_smi(this, (*this).type_, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_smi(
        this: *const Self,
        arg: V<Smi>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}

impl BuiltinCheckMaglevType {
    pub const FUNCTION: Builtin = builtin::CheckMaglevType;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 3 },
        consumes: EffectDimensions { bits: 76 },
        bits: 4,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinAdd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseAnd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseOr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseXor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinDivide {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinEqual {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinExponentiate {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GreaterThan {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GreaterThanOrEqual {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LessThan {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LessThanOrEqual {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinModulus {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinMultiply {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftLeft {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinShiftRight {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftRightLogical {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictEqual {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinSubtract {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddArguments {
    pub left: V<Object>,
    pub right: V<Object>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddArguments_2 {
    pub left: V<Object>,
    pub right: V<Object>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddArguments_3 {
    pub left: V<Object>,
    pub right: V<Object>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddArguments_4 {
    pub left: V<Object>,
    pub right: V<Object>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddArguments_5 {
    pub left: V<Object>,
    pub right: V<Object>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddArguments_6 {
    pub left: V<Object>,
    pub right: V<Object>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddArguments_7 {
    pub left: V<Object>,
    pub right: V<Object>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddArguments_8 {
    pub left: V<Object>,
    pub right: V<Object>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddArguments_9 {
    pub left: V<Object>,
    pub right: V<Object>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddArguments_10 {
    pub left: V<Object>,
    pub right: V<Object>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddArguments_11 {
    pub left: V<Object>,
    pub right: V<Object>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddArguments_12 {
    pub left: V<Object>,
    pub right: V<Object>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddArguments_13 {
    pub left: V<Object>,
    pub right: V<Object>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddArguments_14 {
    pub left: V<Object>,
    pub right: V<Object>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddArguments_15 {
    pub left: V<Object>,
    pub right: V<Object>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddArguments_16 {
    pub left: V<Object>,
    pub right: V<Object>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddArguments_17 {
    pub left: V<Object>,
    pub right: V<Object>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddArguments_18 {
    pub left: V<Object>,
    pub right: V<Object>,
}

impl AddArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_2(this, (*this).right, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_2(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}

impl AddArguments_2 {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_2(this, (*this).right, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_2(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}

impl AddArguments_3 {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_2(this, (*this).right, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_2(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}

impl AddArguments_4 {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_2(this, (*this).right, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_2(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}

impl AddArguments_5 {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_2(this, (*this).right, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_2(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}

impl AddArguments_6 {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_2(this, (*this).right, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_2(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}

impl AddArguments_7 {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_2(this, (*this).right, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_2(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}

impl AddArguments_8 {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_2(this, (*this).right, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_2(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}

impl AddArguments_9 {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_2(this, (*this).right, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_2(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}

impl AddArguments_10 {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_2(this, (*this).right, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_2(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}

impl AddArguments_11 {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_2(this, (*this).right, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_2(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}

impl AddArguments_12 {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_2(this, (*this).right, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_2(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}

impl AddArguments_13 {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_2(this, (*this).right, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_2(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}

impl AddArguments_14 {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_2(this, (*this).right, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_2(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}

impl AddArguments_15 {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_2(this, (*this).right, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_2(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}

impl AddArguments_16 {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_2(this, (*this).right, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_2(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}

impl AddArguments_17 {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_2(this, (*this).right, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_2(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}

impl AddArguments_18 {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_2(this, (*this).right, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_2(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}

impl BuiltinAdd {
    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const FUNCTION: Builtin = builtin::Add;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };
}

impl BitwiseAnd {
    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const FUNCTION: Builtin = builtin::BitwiseAnd;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };
}

impl BitwiseOr {
    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const FUNCTION: Builtin = builtin::BitwiseOr;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };
}

impl BitwiseXor {
    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const FUNCTION: Builtin = builtin::BitwiseXor;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };
}

impl BuiltinDivide {
    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const FUNCTION: Builtin = builtin::Divide;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };
}

impl BuiltinEqual {
    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const FUNCTION: Builtin = builtin::Equal;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };
}

impl BuiltinExponentiate {
    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const FUNCTION: Builtin = builtin::Exponentiate;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };
}

impl GreaterThan {
    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const FUNCTION: Builtin = builtin::GreaterThan;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };
}

impl GreaterThanOrEqual {
    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const FUNCTION: Builtin = builtin::GreaterThanOrEqual;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };
}

impl LessThan {
    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const FUNCTION: Builtin = builtin::LessThan;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };
}

impl LessThanOrEqual {
    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const FUNCTION: Builtin = builtin::LessThanOrEqual;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };
}

impl BuiltinModulus {
    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const FUNCTION: Builtin = builtin::Modulus;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };
}

impl BuiltinMultiply {
    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const FUNCTION: Builtin = builtin::Multiply;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };
}

impl ShiftLeft {
    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const FUNCTION: Builtin = builtin::ShiftLeft;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };
}

impl BuiltinShiftRight {
    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const FUNCTION: Builtin = builtin::ShiftRight;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };
}

impl ShiftRightLogical {
    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const FUNCTION: Builtin = builtin::ShiftRightLogical;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };
}

impl StrictEqual {
    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const FUNCTION: Builtin = builtin::StrictEqual;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };
}

impl BuiltinSubtract {
    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const FUNCTION: Builtin = builtin::Subtract;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseNot {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinDecrement {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinIncrement {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinNegate {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseNotArguments {
    pub input: V<Object>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseNotArguments_2 {
    pub input: V<Object>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseNotArguments_3 {
    pub input: V<Object>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseNotArguments_4 {
    pub input: V<Object>,
}

impl BitwiseNotArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).input, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}

impl BitwiseNotArguments_2 {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).input, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}

impl BitwiseNotArguments_3 {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).input, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}

impl BitwiseNotArguments_4 {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).input, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}

impl BitwiseNot {
    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const FUNCTION: Builtin = builtin::BitwiseNot;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };
}

impl BuiltinDecrement {
    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const FUNCTION: Builtin = builtin::Decrement;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };
}

impl BuiltinIncrement {
    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const FUNCTION: Builtin = builtin::Increment;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };
}

impl BuiltinNegate {
    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const FUNCTION: Builtin = builtin::Negate;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DetachContextCell {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DetachContextCellArguments {
    pub the_context: V<Context>,
    pub new_value: V<Object>,
    pub i: V<WordWithBits<64>>,
}

impl DetachContextCellArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).the_context, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Context>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_object(this, (*this).new_value, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_object(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
        Self::collect_arguments_3(this, args, false, IndexTag::<2> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_3(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<2>,
    ) {
        Self::collect_arguments_impl_word64(this, (*this).i, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_word64(
        this: *const Self,
        arg: V<WordWithBits<64>>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<2>,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}

impl DetachContextCell {
    pub const FUNCTION: Builtin = builtin::DetachContextCell;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 7 },
        consumes: EffectDimensions { bits: 77 },
        bits: 4,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToNumber {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToNumberArguments {
    pub input: V<Object>,
}

impl ToNumberArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).input, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}

impl ToNumber {
    pub const FUNCTION: Builtin = builtin::ToNumber;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToNumeric {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToNumericArguments {
    pub input: V<Object>,
}

impl ToNumericArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).input, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}

impl ToNumeric {
    pub const FUNCTION: Builtin = builtin::ToNumeric;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonNumberToNumeric {
    pub _empty: u8,
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonNumberToNumericArguments {
    pub input: V<UnionStringBigInt>,
}

#[cfg(feature = "builtins")]
impl NonNumberToNumericArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).input, args, must_be_nullopt, tag);
    }
}

impl NonNumberToNumeric {
    pub const FUNCTION: Builtin = builtin::NonNumberToNumeric;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyFastSmiOrObjectElements {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyFastSmiOrObjectElementsArguments {
    pub object: V<Object>,
}

impl CopyFastSmiOrObjectElementsArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).object, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}

impl CopyFastSmiOrObjectElements {
    pub const FUNCTION: Builtin = builtin::CopyFastSmiOrObjectElements;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 31 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindOrderedHashEntry<const B: i32> {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindOrderedHashEntryArguments<const B: i32> {
    pub table: V<Object>,
    pub key: V<Object>,
}

impl<const B: i32> FindOrderedHashEntryArguments<B> {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).table, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_2(this, (*this).key, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_2(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}

impl FindOrderedHashEntry<531> {
    pub const FUNCTION: Builtin = 531;
}

impl FindOrderedHashEntry<763> {
    pub const FUNCTION: Builtin = 763;
}

pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

pub const FIND_ORDERED_HASH_ENTRY_PROPERTIES: Flags<OperatorProperty, u8> =
    Flags::<OperatorProperty, u8, u8> { mask: 96, _of: std::marker::PhantomData };

/// Looking up a string key can internalize it in place into a ThinString.
pub const FIND_ORDERED_HASH_ENTRY_EFFECTS: OpEffects = OpEffects {
    produces: EffectDimensions { bits: 23 },
    consumes: EffectDimensions { bits: 109 },
    bits: 7,
    unused_padding_2: 0,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapLookupHashIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapLookupHashIndexArguments {
    pub table: V<EphemeronHashTable>,
    pub key: V<Object>,
}

impl WeakMapLookupHashIndexArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).table, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<EphemeronHashTable>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_object(this, (*this).key, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_object(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}

impl WeakMapLookupHashIndex {
    pub const FUNCTION: Builtin = builtin::WeakMapLookupHashIndex;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 3 },
        consumes: EffectDimensions { bits: 76 },
        bits: 0,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowFastElements<const B: i32> {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowFastElementsArguments<const B: i32> {
    pub object: V<Object>,
    pub size: V<Smi>,
}

impl<const B: i32> GrowFastElementsArguments<B> {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).object, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_smi(this, (*this).size, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_smi(
        this: *const Self,
        arg: V<Smi>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}

impl GrowFastElements<136> {
    pub const FUNCTION: Builtin = 136;
}

impl GrowFastElements<137> {
    pub const FUNCTION: Builtin = 137;
}

pub const GROW_FAST_ELEMENTS_CAN_TRIGGER_LAZY_DEOPT: bool = false;

pub const GROW_FAST_ELEMENTS_PROPERTIES: Flags<OperatorProperty, u8> =
    Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: std::marker::PhantomData };

pub const GROW_FAST_ELEMENTS_EFFECTS: OpEffects = OpEffects {
    produces: EffectDimensions { bits: 31 },
    consumes: EffectDimensions { bits: 111 },
    bits: 7,
    unused_padding_2: 0,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewArgumentsElements<const B: i32> {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewArgumentsElementsArguments<const B: i32> {
    pub frame: V<WordWithBits<64>>,
    pub formal_parameter_count: V<WordWithBits<64>>,
    pub arguments_count: V<Smi>,
}

impl<const B: i32> NewArgumentsElementsArguments<B> {
    /// TODO(nicohartmann@): First argument should be replaced by a proper
    /// RawPtr.
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        // TODO(nicohartmann@): First argument should be replaced by a proper
        // RawPtr.
        Self::collect_arguments_impl(this, (*this).frame, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<WordWithBits<64>>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        // TODO(nicohartmann@): First argument should be replaced by a proper
        // RawPtr.
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_2(this, (*this).formal_parameter_count, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_2(
        this: *const Self,
        arg: V<WordWithBits<64>>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
        Self::collect_arguments_3(this, args, false, IndexTag::<2> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_3(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<2>,
    ) {
        Self::collect_arguments_impl_smi(this, (*this).arguments_count, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_smi(
        this: *const Self,
        arg: V<Smi>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<2>,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}

impl NewArgumentsElements<1414> {
    pub const FUNCTION: Builtin = 1414;
}

impl NewArgumentsElements<1412> {
    pub const FUNCTION: Builtin = 1412;
}

impl NewArgumentsElements<1413> {
    pub const FUNCTION: Builtin = 1413;
}

pub const NEW_ARGUMENTS_ELEMENTS_CAN_TRIGGER_LAZY_DEOPT: bool = false;

pub const NEW_ARGUMENTS_ELEMENTS_PROPERTIES: Flags<OperatorProperty, u8> =
    Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: std::marker::PhantomData };

pub const NEW_ARGUMENTS_ELEMENTS_EFFECTS: OpEffects = OpEffects {
    produces: EffectDimensions { bits: 16 },
    consumes: EffectDimensions { bits: 96 },
    bits: 3,
    unused_padding_2: 0,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinInt32ToString {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Int32ToStringArguments {
    pub input: V<WordWithBits<32>>,
}

impl Int32ToStringArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).input, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<WordWithBits<32>>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}

impl BuiltinInt32ToString {
    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };

    pub const FUNCTION: Builtin = builtin::Int32ToString;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinFloat64ToString {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Float64ToStringArguments {
    pub input: V<FloatWithBits<64>>,
}

impl Float64ToStringArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).input, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<FloatWithBits<64>>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}

impl BuiltinFloat64ToString {
    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };

    pub const FUNCTION: Builtin = builtin::Float64ToString;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinSmiToString {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmiToStringArguments {
    pub input: V<Smi>,
}

impl SmiToStringArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).input, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Smi>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}

impl BuiltinSmiToString {
    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };

    pub const FUNCTION: Builtin = builtin::SmiToString;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinNumberToString {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NumberToStringArguments {
    pub input: VNumber,
}

impl NumberToStringArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).input, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: VNumber,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}

impl BuiltinNumberToString {
    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };

    pub const FUNCTION: Builtin = builtin::NumberToString;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinToString {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToStringArguments {
    pub o: V<Object>,
}

impl ToStringArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).o, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}

impl BuiltinToString {
    pub const FUNCTION: Builtin = builtin::ToString;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlainPrimitiveToNumber {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlainPrimitiveToNumberArguments {
    pub input: V<UnionHeapNumberString>,
}

impl PlainPrimitiveToNumberArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).input, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<UnionHeapNumberString>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}

impl PlainPrimitiveToNumber {
    pub const FUNCTION: Builtin = builtin::PlainPrimitiveToNumber;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SameValue {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SameValueArguments {
    pub left: V<Object>,
    pub right: V<Object>,
}

impl SameValueArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_2(this, (*this).right, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_2(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}

impl SameValue {
    pub const FUNCTION: Builtin = builtin::SameValue;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 3,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SameValueNumbersOnly {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SameValueNumbersOnlyArguments {
    pub left: V<Object>,
    pub right: V<Object>,
}

impl SameValueNumbersOnlyArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_2(this, (*this).right, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_2(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}

impl SameValueNumbersOnly {
    pub const FUNCTION: Builtin = builtin::SameValueNumbersOnly;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 3 },
        consumes: EffectDimensions { bits: 76 },
        bits: 0,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringAddNoMapCheck {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringAddNoMapCheckArguments {
    pub left: V<String>,
    pub right: V<String>,
}

impl StringAddNoMapCheckArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<String>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_2(this, (*this).right, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_2(
        this: *const Self,
        arg: V<String>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}

impl StringAddNoMapCheck {
    pub const FUNCTION: Builtin = builtin::StringAdd_NoMapCheck;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: 80, _of: std::marker::PhantomData };

    /// This will only write in a fresh object, so the writes are not visible
    /// from Turboshaft, and can_allocate is enough.
    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinStringEqual {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringEqualArguments {
    pub left: V<String>,
    pub right: V<String>,
    pub length: V<WordWithBits<64>>,
}

impl StringEqualArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<String>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_2(this, (*this).right, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_2(
        this: *const Self,
        arg: V<String>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
        Self::collect_arguments_3(this, args, false, IndexTag::<2> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_3(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<2>,
    ) {
        Self::collect_arguments_impl_word64(this, (*this).length, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_word64(
        this: *const Self,
        arg: V<WordWithBits<64>>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<2>,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}

impl BuiltinStringEqual {
    pub const FUNCTION: Builtin = builtin::StringEqual;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: std::marker::PhantomData };

    /// If the strings aren't flat, StringEqual could flatten them, which will
    /// allocate new strings.
    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringFromCodePointAt {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringFromCodePointAtArguments {
    pub receiver: V<String>,
    pub position: V<WordWithBits<64>>,
}

impl StringFromCodePointAtArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).receiver, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<String>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_word64(this, (*this).position, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_word64(
        this: *const Self,
        arg: V<WordWithBits<64>>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}

impl StringFromCodePointAt {
    pub const FUNCTION: Builtin = builtin::StringFromCodePointAt;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinStringIndexOf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringIndexOfArguments {
    pub s: V<String>,
    pub search_string: V<String>,
    pub start: V<Smi>,
}

impl StringIndexOfArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).s, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<String>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_2(this, (*this).search_string, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_2(
        this: *const Self,
        arg: V<String>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
        Self::collect_arguments_3(this, args, false, IndexTag::<2> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_3(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<2>,
    ) {
        Self::collect_arguments_impl_smi(this, (*this).start, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_smi(
        this: *const Self,
        arg: V<Smi>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<2>,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}

impl BuiltinStringIndexOf {
    pub const FUNCTION: Builtin = builtin::StringIndexOf;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: std::marker::PhantomData };

    /// StringIndexOf does a ToString on the receiver, which can allocate a new
    /// string.
    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinStringComparison<const B: i32> {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringComparisonArguments<const B: i32> {
    pub left: V<String>,
    pub right: V<String>,
}

impl<const B: i32> StringComparisonArguments<B> {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<String>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_2(this, (*this).right, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_2(
        this: *const Self,
        arg: V<String>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}

impl BuiltinStringComparison<78> {
    pub const FUNCTION: Builtin = 78;
}

impl BuiltinStringComparison<79> {
    pub const FUNCTION: Builtin = 79;
}

pub const STRING_COMPARISON_CAN_TRIGGER_LAZY_DEOPT: bool = false;

pub const STRING_COMPARISON_PROPERTIES: Flags<OperatorProperty, u8> =
    Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: std::marker::PhantomData };

pub const STRING_COMPARISON_EFFECTS: OpEffects = OpEffects {
    produces: EffectDimensions { bits: 19 },
    consumes: EffectDimensions { bits: 108 },
    bits: 2,
    unused_padding_2: 0,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinStringSubstring {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringSubstringArguments {
    pub string: V<String>,
    pub from: V<WordWithBits<64>>,
    pub to: V<WordWithBits<64>>,
}

impl StringSubstringArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).string, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<String>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_word64(this, (*this).from, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_word64(
        this: *const Self,
        arg: V<WordWithBits<64>>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
        Self::collect_arguments_3(this, args, false, IndexTag::<2> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_3(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<2>,
    ) {
        Self::collect_arguments_impl_word64_2(this, (*this).to, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_word64_2(
        this: *const Self,
        arg: V<WordWithBits<64>>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<2>,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}

impl BuiltinStringSubstring {
    pub const FUNCTION: Builtin = builtin::StringSubstring;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringToLowerCaseIntl {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringToLowerCaseIntlArguments {
    pub string: V<String>,
}

impl StringToLowerCaseIntlArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).string, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<String>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}

impl StringToLowerCaseIntl {
    pub const FUNCTION: Builtin = builtin::StringToLowerCaseIntl;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: 28, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringFastLocaleCompare {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringFastLocaleCompareArguments {
    pub locale_compare_fn: V<JSFunction>,
    pub left: V<Object>,
    pub right: V<Object>,
    pub locales: VStringUndefined,
}

impl StringFastLocaleCompareArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).locale_compare_fn, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<JSFunction>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_object(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_object(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
        Self::collect_arguments_3(this, args, false, IndexTag::<2> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_3(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<2>,
    ) {
        Self::collect_arguments_impl_object_2(this, (*this).right, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_object_2(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<2>,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
        Self::collect_arguments_4(this, args, false, IndexTag::<3> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_4(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<3>,
    ) {
        Self::collect_arguments_impl_string(this, (*this).locales, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_string(
        this: *const Self,
        arg: VStringUndefined,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<3>,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}

impl StringFastLocaleCompare {
    pub const FUNCTION: Builtin = builtin::StringFastLocaleCompare;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };

    /// The bailout calls back into JS via String.prototype.localeCompare, so
    /// worst-case effects.
    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringToNumber {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringToNumberArguments {
    pub input: V<String>,
}

impl StringToNumberArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).input, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<String>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}

impl StringToNumber {
    pub const FUNCTION: Builtin = builtin::StringToNumber;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinToBoolean {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToBooleanArguments {
    pub input: V<Object>,
}

impl ToBooleanArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).input, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}

impl BuiltinToBoolean {
    pub const FUNCTION: Builtin = builtin::ToBoolean;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 3 },
        consumes: EffectDimensions { bits: 76 },
        bits: 0,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinToObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToObjectArguments {
    pub input: V<Object>,
}

impl ToObjectArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).input, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}

impl BuiltinToObject {
    pub const FUNCTION: Builtin = builtin::ToObject;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 3,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCreateFunctionContext<const B: i32> {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateFunctionContextArguments<const B: i32> {
    pub scope_info: V<ScopeInfo>,
    pub slots: V<WordWithBits<32>>,
}

impl<const B: i32> CreateFunctionContextArguments<B> {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).scope_info, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<ScopeInfo>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_word32(this, (*this).slots, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_word32(
        this: *const Self,
        arg: V<WordWithBits<32>>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}

impl BuiltinCreateFunctionContext<1066> {
    pub const FUNCTION: Builtin = 1066;
}

impl BuiltinCreateFunctionContext<1067> {
    pub const FUNCTION: Builtin = 1067;
}

pub const CREATE_FUNCTION_CONTEXT_CAN_TRIGGER_LAZY_DEOPT: bool = true;

pub const CREATE_FUNCTION_CONTEXT_PROPERTIES: Flags<OperatorProperty, u8> =
    Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: std::marker::PhantomData };

pub const CREATE_FUNCTION_CONTEXT_EFFECTS: OpEffects = OpEffects {
    produces: EffectDimensions { bits: 19 },
    consumes: EffectDimensions { bits: 108 },
    bits: 3,
    unused_padding_2: 0,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastNewClosure {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastNewClosureArguments {
    pub shared_function_info: V<SharedFunctionInfo>,
    pub feedback_cell: V<FeedbackCell>,
}

impl FastNewClosureArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).shared_function_info, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<SharedFunctionInfo>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_feedback_cell(this, (*this).feedback_cell, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_feedback_cell(
        this: *const Self,
        arg: V<FeedbackCell>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}

impl FastNewClosure {
    pub const FUNCTION: Builtin = builtin::FastNewClosure;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: 112, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 31 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinTypeof {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeofArguments {
    pub object: V<Object>,
}

impl TypeofArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).object, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}

impl BuiltinTypeof {
    pub const FUNCTION: Builtin = builtin::Typeof;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 3 },
        consumes: EffectDimensions { bits: 76 },
        bits: 0,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTypeAssertionFailed {
    pub _empty: u8,
}

impl WasmTypeAssertionFailed {
    pub const FUNCTION: Builtin = builtin::WasmTypeAssertionFailed;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: 96, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 0 },
        consumes: EffectDimensions { bits: 64 },
        bits: 4,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRefFunc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRefFuncArguments {
    pub wasm_instance: V<WasmTrustedInstanceData>,
    pub function_index: V<WordWithBits<32>>,
}

impl WasmRefFuncArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).wasm_instance, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<WasmTrustedInstanceData>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_word32(this, (*this).function_index, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_word32(
        this: *const Self,
        arg: V<WordWithBits<32>>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}

impl WasmRefFunc {
    pub const FUNCTION: Builtin = builtin::WasmRefFunc;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoThrow as u8, _of: std::marker::PhantomData };

    /// TODO(nicohartmann@): Use more precise effects.
    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinLoadIC {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadICArguments {
    pub object: V<Object>,
    pub name: V<Name>,
    pub slot: V<Object>,
    pub vector: V<HeapObject>,
}

impl LoadICArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).object, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_name(this, (*this).name, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_name(
        this: *const Self,
        arg: V<Name>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
        Self::collect_arguments_3(this, args, false, IndexTag::<2> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_3(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<2>,
    ) {
        Self::collect_arguments_impl_2(this, (*this).slot, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_2(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<2>,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
        Self::collect_arguments_4(this, args, false, IndexTag::<3> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_4(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<3>,
    ) {
        Self::collect_arguments_impl_heap_object(this, (*this).vector, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_heap_object(
        this: *const Self,
        arg: V<HeapObject>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<3>,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}

impl BuiltinLoadIC {
    pub const FUNCTION: Builtin = builtin::LoadIC;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadSuperIC {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadSuperICArguments {
    pub receiver: V<Object>,
    pub lookup_start_object: V<Object>,
    pub name: V<Name>,
    pub slot: V<Object>,
    pub vector: V<HeapObject>,
}

impl LoadSuperICArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).receiver, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
        Self::collect_arguments_2(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_2(this, (*this).lookup_start_object, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_2(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
        Self::collect_arguments_3(this, args, false, IndexTag::<2> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_3(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<2>,
    ) {
        Self::collect_arguments_impl_name(this, (*this).name, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_name(
        this: *const Self,
        arg: V<Name>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<2>,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
        Self::collect_arguments_4(this, args, false, IndexTag::<3> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_4(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<3>,
    ) {
        Self::collect_arguments_impl_3(this, (*this).slot, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_3(
        this: *const Self,
        arg: V<Object>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<3>,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
        Self::collect_arguments_5(this, args, false, IndexTag::<4> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn collect_arguments_5(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<4>,
    ) {
        Self::collect_arguments_impl_heap_object(this, (*this).vector, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_heap_object(
        this: *const Self,
        arg: V<HeapObject>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<4>,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}

impl LoadSuperIC {
    pub const FUNCTION: Builtin = builtin::LoadSuperIC;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

pub trait CollectArguments: Sized {
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    );
}

impl CollectArguments for CheckTurbofanTypeArguments {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        CheckTurbofanTypeArguments::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for CheckMaglevTypeArguments {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        CheckMaglevTypeArguments::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for AddArguments {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        AddArguments::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for AddArguments_2 {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        AddArguments_2::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for AddArguments_3 {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        AddArguments_3::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for AddArguments_4 {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        AddArguments_4::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for AddArguments_5 {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        AddArguments_5::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for AddArguments_6 {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        AddArguments_6::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for AddArguments_7 {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        AddArguments_7::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for AddArguments_8 {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        AddArguments_8::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for AddArguments_9 {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        AddArguments_9::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for AddArguments_10 {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        AddArguments_10::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for AddArguments_11 {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        AddArguments_11::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for AddArguments_12 {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        AddArguments_12::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for AddArguments_13 {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        AddArguments_13::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for AddArguments_14 {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        AddArguments_14::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for AddArguments_15 {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        AddArguments_15::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for AddArguments_16 {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        AddArguments_16::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for AddArguments_17 {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        AddArguments_17::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for AddArguments_18 {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        AddArguments_18::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for BitwiseNotArguments {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        BitwiseNotArguments::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for BitwiseNotArguments_2 {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        BitwiseNotArguments_2::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for BitwiseNotArguments_3 {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        BitwiseNotArguments_3::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for BitwiseNotArguments_4 {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        BitwiseNotArguments_4::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for DetachContextCellArguments {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        DetachContextCellArguments::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for ToNumberArguments {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        ToNumberArguments::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for ToNumericArguments {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        ToNumericArguments::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

#[cfg(feature = "builtins")]
impl CollectArguments for NonNumberToNumericArguments {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        NonNumberToNumericArguments::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for CopyFastSmiOrObjectElementsArguments {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        CopyFastSmiOrObjectElementsArguments::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl<const B: i32> CollectArguments for FindOrderedHashEntryArguments<B> {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        FindOrderedHashEntryArguments::<B>::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for WeakMapLookupHashIndexArguments {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        WeakMapLookupHashIndexArguments::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl<const B: i32> CollectArguments for GrowFastElementsArguments<B> {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        GrowFastElementsArguments::<B>::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl<const B: i32> CollectArguments for NewArgumentsElementsArguments<B> {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        NewArgumentsElementsArguments::<B>::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for Int32ToStringArguments {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Int32ToStringArguments::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for Float64ToStringArguments {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Float64ToStringArguments::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for SmiToStringArguments {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        SmiToStringArguments::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for NumberToStringArguments {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        NumberToStringArguments::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for ToStringArguments {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        ToStringArguments::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for PlainPrimitiveToNumberArguments {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        PlainPrimitiveToNumberArguments::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for SameValueArguments {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        SameValueArguments::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for SameValueNumbersOnlyArguments {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        SameValueNumbersOnlyArguments::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for StringAddNoMapCheckArguments {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        StringAddNoMapCheckArguments::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for StringEqualArguments {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        StringEqualArguments::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for StringFromCodePointAtArguments {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        StringFromCodePointAtArguments::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for StringIndexOfArguments {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        StringIndexOfArguments::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl<const B: i32> CollectArguments for StringComparisonArguments<B> {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        StringComparisonArguments::<B>::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for StringSubstringArguments {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        StringSubstringArguments::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for StringToLowerCaseIntlArguments {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        StringToLowerCaseIntlArguments::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for StringFastLocaleCompareArguments {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        StringFastLocaleCompareArguments::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for StringToNumberArguments {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        StringToNumberArguments::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for ToBooleanArguments {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        ToBooleanArguments::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for ToObjectArguments {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        ToObjectArguments::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl<const B: i32> CollectArguments for CreateFunctionContextArguments<B> {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        CreateFunctionContextArguments::<B>::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for FastNewClosureArguments {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        FastNewClosureArguments::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for TypeofArguments {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        TypeofArguments::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for WasmRefFuncArguments {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        WasmRefFuncArguments::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for LoadICArguments {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        LoadICArguments::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for LoadSuperICArguments {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        LoadSuperICArguments::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptorDescriptor<Derived> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Derived>,
}

impl BuiltinCallDescriptorDescriptor<ThrowDataViewDetachedError> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(ThrowDataViewDetachedError::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if ThrowDataViewDetachedError::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            ThrowDataViewDetachedError::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(ThrowDataViewDetachedError::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<ThrowDataViewOutOfBounds> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(ThrowDataViewOutOfBounds::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if ThrowDataViewOutOfBounds::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            ThrowDataViewOutOfBounds::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(ThrowDataViewOutOfBounds::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<ThrowDataViewTypeError> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(ThrowDataViewTypeError::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if ThrowDataViewTypeError::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            ThrowDataViewTypeError::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(ThrowDataViewTypeError::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<ThrowIndexOfCalledOnNull> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(ThrowIndexOfCalledOnNull::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if ThrowIndexOfCalledOnNull::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            ThrowIndexOfCalledOnNull::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(ThrowIndexOfCalledOnNull::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<ThrowToLowerCaseCalledOnNull> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(ThrowToLowerCaseCalledOnNull::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if ThrowToLowerCaseCalledOnNull::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            ThrowToLowerCaseCalledOnNull::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(ThrowToLowerCaseCalledOnNull::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmAllocateDescriptorStruct> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmAllocateDescriptorStruct::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmAllocateDescriptorStruct::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmAllocateDescriptorStruct::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(WasmAllocateDescriptorStruct::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmAllocateFixedArray> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmAllocateFixedArray::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmAllocateFixedArray::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmAllocateFixedArray::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(WasmAllocateFixedArray::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmArrayInitSegment> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmArrayInitSegment::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmArrayInitSegment::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmArrayInitSegment::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(WasmArrayInitSegment::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmArrayNewSegment> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmArrayNewSegment::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmArrayNewSegment::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmArrayNewSegment::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(WasmArrayNewSegment::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmFXResume> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmFXResume::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmFXResume::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmFXResume::PROPERTIES,
            call_mode,
        );
        let can_throw = bitand_4::<OperatorProperty, u8>(WasmFXResume::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmFXResumeThrow> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmFXResumeThrow::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmFXResumeThrow::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmFXResumeThrow::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(WasmFXResumeThrow::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmFXResumeThrowRef> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmFXResumeThrowRef::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmFXResumeThrowRef::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmFXResumeThrowRef::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(WasmFXResumeThrowRef::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmFXSuspend> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmFXSuspend::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmFXSuspend::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmFXSuspend::PROPERTIES,
            call_mode,
        );
        let can_throw = bitand_4::<OperatorProperty, u8>(WasmFXSuspend::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmFXSwitch> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmFXSwitch::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmFXSwitch::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmFXSwitch::PROPERTIES,
            call_mode,
        );
        let can_throw = bitand_4::<OperatorProperty, u8>(WasmFXSwitch::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmFastApiCallTypeCheckAndUpdateIC> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmFastApiCallTypeCheckAndUpdateIC::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmFastApiCallTypeCheckAndUpdateIC::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmFastApiCallTypeCheckAndUpdateIC::PROPERTIES,
            call_mode,
        );
        let can_throw = bitand_4::<OperatorProperty, u8>(
            WasmFastApiCallTypeCheckAndUpdateIC::PROPERTIES,
            OperatorProperty::NoThrow,
        )
        .not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmFloat64ToString> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmFloat64ToString::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmFloat64ToString::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmFloat64ToString::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(WasmFloat64ToString::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmFunctionTableGet> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmFunctionTableGet::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmFunctionTableGet::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmFunctionTableGet::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(WasmFunctionTableGet::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmGetOwnProperty> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmGetOwnProperty::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmGetOwnProperty::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmGetOwnProperty::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(WasmGetOwnProperty::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmI32AtomicWait> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmI32AtomicWait::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmI32AtomicWait::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmI32AtomicWait::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(WasmI32AtomicWait::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmI64AtomicWait> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmI64AtomicWait::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmI64AtomicWait::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmI64AtomicWait::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(WasmI64AtomicWait::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmIntToString> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmIntToString::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmIntToString::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmIntToString::PROPERTIES,
            call_mode,
        );
        let can_throw = bitand_4::<OperatorProperty, u8>(WasmIntToString::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmJSStringEqual> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmJSStringEqual::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmJSStringEqual::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmJSStringEqual::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(WasmJSStringEqual::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmManagedObjectWait32> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmManagedObjectWait32::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmManagedObjectWait32::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmManagedObjectWait32::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(WasmManagedObjectWait32::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmManagedObjectWait64> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmManagedObjectWait64::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmManagedObjectWait64::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmManagedObjectWait64::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(WasmManagedObjectWait64::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmManagedObjectWaitRef> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmManagedObjectWaitRef::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmManagedObjectWaitRef::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmManagedObjectWaitRef::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(WasmManagedObjectWaitRef::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmMemoryGrow> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmMemoryGrow::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmMemoryGrow::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmMemoryGrow::PROPERTIES,
            call_mode,
        );
        let can_throw = bitand_4::<OperatorProperty, u8>(WasmMemoryGrow::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmPropagateException> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmPropagateException::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmPropagateException::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmPropagateException::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(WasmPropagateException::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmRethrow> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmRethrow::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmRethrow::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmRethrow::PROPERTIES,
            call_mode,
        );
        let can_throw = bitand_4::<OperatorProperty, u8>(WasmRethrow::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmStringAddNoMapCheck> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmStringAddNoMapCheck::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmStringAddNoMapCheck::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmStringAddNoMapCheck::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(WasmStringAddNoMapCheck::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmStringAddNoMapCheckShared> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmStringAddNoMapCheckShared::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmStringAddNoMapCheckShared::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmStringAddNoMapCheckShared::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(WasmStringAddNoMapCheckShared::PROPERTIES, OperatorProperty::NoThrow)
                .not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmStringAsIter> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmStringAsIter::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmStringAsIter::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmStringAsIter::PROPERTIES,
            call_mode,
        );
        let can_throw = bitand_4::<OperatorProperty, u8>(WasmStringAsIter::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmStringAsWtf16> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmStringAsWtf16::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmStringAsWtf16::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmStringAsWtf16::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(WasmStringAsWtf16::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmStringAsWtf8> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmStringAsWtf8::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmStringAsWtf8::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmStringAsWtf8::PROPERTIES,
            call_mode,
        );
        let can_throw = bitand_4::<OperatorProperty, u8>(WasmStringAsWtf8::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmStringCodePointAt> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmStringCodePointAt::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmStringCodePointAt::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmStringCodePointAt::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(WasmStringCodePointAt::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmStringCompare> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmStringCompare::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmStringCompare::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmStringCompare::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(WasmStringCompare::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmStringConst> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmStringConst::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmStringConst::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmStringConst::PROPERTIES,
            call_mode,
        );
        let can_throw = bitand_4::<OperatorProperty, u8>(WasmStringConst::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmStringEncodeWtf16> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmStringEncodeWtf16::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmStringEncodeWtf16::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmStringEncodeWtf16::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(WasmStringEncodeWtf16::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmStringEncodeWtf16Array> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmStringEncodeWtf16Array::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmStringEncodeWtf16Array::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmStringEncodeWtf16Array::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(WasmStringEncodeWtf16Array::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmStringEncodeWtf8> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmStringEncodeWtf8::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmStringEncodeWtf8::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmStringEncodeWtf8::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(WasmStringEncodeWtf8::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmStringEncodeWtf8Array> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmStringEncodeWtf8Array::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmStringEncodeWtf8Array::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmStringEncodeWtf8Array::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(WasmStringEncodeWtf8Array::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmStringFromCodePoint> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmStringFromCodePoint::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmStringFromCodePoint::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmStringFromCodePoint::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(WasmStringFromCodePoint::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmStringFromDataSegment> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmStringFromDataSegment::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmStringFromDataSegment::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmStringFromDataSegment::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(WasmStringFromDataSegment::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmStringHash> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmStringHash::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmStringHash::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmStringHash::PROPERTIES,
            call_mode,
        );
        let can_throw = bitand_4::<OperatorProperty, u8>(WasmStringHash::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmStringIndexOf> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmStringIndexOf::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmStringIndexOf::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmStringIndexOf::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(WasmStringIndexOf::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmStringIsUSVSequence> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmStringIsUSVSequence::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmStringIsUSVSequence::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmStringIsUSVSequence::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(WasmStringIsUSVSequence::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmStringMeasureUtf8> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmStringMeasureUtf8::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmStringMeasureUtf8::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmStringMeasureUtf8::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(WasmStringMeasureUtf8::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmStringMeasureWtf8> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmStringMeasureWtf8::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmStringMeasureWtf8::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmStringMeasureWtf8::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(WasmStringMeasureWtf8::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmStringNewWtf16> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmStringNewWtf16::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmStringNewWtf16::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmStringNewWtf16::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(WasmStringNewWtf16::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmStringNewWtf16Array> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmStringNewWtf16Array::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmStringNewWtf16Array::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmStringNewWtf16Array::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(WasmStringNewWtf16Array::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmStringNewWtf8> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmStringNewWtf8::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmStringNewWtf8::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmStringNewWtf8::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(WasmStringNewWtf8::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmStringNewWtf8Array> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmStringNewWtf8Array::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmStringNewWtf8Array::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmStringNewWtf8Array::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(WasmStringNewWtf8Array::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmStringSliceShared> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmStringSliceShared::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmStringSliceShared::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmStringSliceShared::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(WasmStringSliceShared::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmStringToDouble> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmStringToDouble::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmStringToDouble::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmStringToDouble::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(WasmStringToDouble::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmStringToLowerCaseIntl> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmStringToLowerCaseIntl::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmStringToLowerCaseIntl::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmStringToLowerCaseIntl::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(WasmStringToLowerCaseIntl::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmStringToUtf8Array> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmStringToUtf8Array::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmStringToUtf8Array::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmStringToUtf8Array::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(WasmStringToUtf8Array::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmStringViewIterAdvance> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmStringViewIterAdvance::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmStringViewIterAdvance::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmStringViewIterAdvance::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(WasmStringViewIterAdvance::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmStringViewIterNext> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmStringViewIterNext::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmStringViewIterNext::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmStringViewIterNext::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(WasmStringViewIterNext::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmStringViewIterRewind> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmStringViewIterRewind::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmStringViewIterRewind::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmStringViewIterRewind::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(WasmStringViewIterRewind::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmStringViewIterSlice> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmStringViewIterSlice::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmStringViewIterSlice::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmStringViewIterSlice::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(WasmStringViewIterSlice::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmStringViewWtf16Encode> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmStringViewWtf16Encode::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmStringViewWtf16Encode::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmStringViewWtf16Encode::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(WasmStringViewWtf16Encode::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmStringViewWtf16GetCodeUnit> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmStringViewWtf16GetCodeUnit::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmStringViewWtf16GetCodeUnit::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmStringViewWtf16GetCodeUnit::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(WasmStringViewWtf16GetCodeUnit::PROPERTIES, OperatorProperty::NoThrow)
                .not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmStringViewWtf16Slice> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmStringViewWtf16Slice::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmStringViewWtf16Slice::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmStringViewWtf16Slice::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(WasmStringViewWtf16Slice::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmStringViewWtf8Advance> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmStringViewWtf8Advance::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmStringViewWtf8Advance::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmStringViewWtf8Advance::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(WasmStringViewWtf8Advance::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmStringViewWtf8Encode> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmStringViewWtf8Encode::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmStringViewWtf8Encode::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmStringViewWtf8Encode::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(WasmStringViewWtf8Encode::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmStringViewWtf8Slice> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmStringViewWtf8Slice::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmStringViewWtf8Slice::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmStringViewWtf8Slice::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(WasmStringViewWtf8Slice::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmTableCopy> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmTableCopy::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmTableCopy::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmTableCopy::PROPERTIES,
            call_mode,
        );
        let can_throw = bitand_4::<OperatorProperty, u8>(WasmTableCopy::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmTableFill> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmTableFill::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmTableFill::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmTableFill::PROPERTIES,
            call_mode,
        );
        let can_throw = bitand_4::<OperatorProperty, u8>(WasmTableFill::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmTableGrow> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmTableGrow::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmTableGrow::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmTableGrow::PROPERTIES,
            call_mode,
        );
        let can_throw = bitand_4::<OperatorProperty, u8>(WasmTableGrow::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmTableInit> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmTableInit::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmTableInit::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmTableInit::PROPERTIES,
            call_mode,
        );
        let can_throw = bitand_4::<OperatorProperty, u8>(WasmTableInit::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmTableSet> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmTableSet::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmTableSet::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmTableSet::PROPERTIES,
            call_mode,
        );
        let can_throw = bitand_4::<OperatorProperty, u8>(WasmTableSet::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmTableSetFuncRef> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmTableSetFuncRef::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmTableSetFuncRef::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmTableSetFuncRef::PROPERTIES,
            call_mode,
        );
        let can_throw =
            bitand_4::<OperatorProperty, u8>(WasmTableSetFuncRef::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmThrow> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmThrow::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmThrow::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmThrow::PROPERTIES,
            call_mode,
        );
        let can_throw = bitand_4::<OperatorProperty, u8>(WasmThrow::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmThrowRef> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmThrowRef::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmThrowRef::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmThrowRef::PROPERTIES,
            call_mode,
        );
        let can_throw = bitand_4::<OperatorProperty, u8>(WasmThrowRef::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptorDescriptor<WasmWaitqueueNew> {
    #[inline]
    pub unsafe fn create(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(WasmWaitqueueNew::FUNCTION);
        let descriptor = Linkage::get_stub_call_descriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmWaitqueueNew::NEEDS_FRAME_STATE && !compiling_builtins {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            WasmWaitqueueNew::PROPERTIES,
            call_mode,
        );
        let can_throw = bitand_4::<OperatorProperty, u8>(WasmWaitqueueNew::PROPERTIES, OperatorProperty::NoThrow).not();
        TSCallDescriptor::create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringAddNoMapCheck {
    pub _empty: u8,
}

impl WasmStringAddNoMapCheck {
    pub const FUNCTION: Builtin = builtin::WasmStringAdd_NoMapCheck;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: 80, _of: std::marker::PhantomData };

    /// This will only write in a fresh object, so the writes are not visible
    /// from Turboshaft, and can_allocate is enough.
    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringAddNoMapCheckShared {
    pub _empty: u8,
}

impl WasmStringAddNoMapCheckShared {
    pub const FUNCTION: Builtin = builtin::WasmStringAdd_NoMapCheck_Shared;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: 80, _of: std::marker::PhantomData };

    /// This will only write in a fresh object, so the writes are not visible
    /// from Turboshaft, and can_allocate is enough.
    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmJSStringEqual {
    pub _empty: u8,
}

impl WasmJSStringEqual {
    pub const FUNCTION: Builtin = builtin::WasmJSStringEqual;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: std::marker::PhantomData };

    /// If the strings aren't flat, StringEqual could flatten them, which will
    /// allocate new strings.
    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringCompare {
    pub _empty: u8,
}

impl WasmStringCompare {
    pub const FUNCTION: Builtin = builtin::WasmStringCompare;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringIndexOf {
    pub _empty: u8,
}

impl WasmStringIndexOf {
    pub const FUNCTION: Builtin = builtin::WasmStringIndexOf;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: std::marker::PhantomData };

    /// StringIndexOf does a ToString on the receiver, which can allocate a new
    /// string.
    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringToLowerCaseIntl {
    pub _empty: u8,
}

impl WasmStringToLowerCaseIntl {
    pub const FUNCTION: Builtin = builtin::WasmStringToLowerCaseIntl;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: 80, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringAsWtf8 {
    pub _empty: u8,
}

impl WasmStringAsWtf8 {
    pub const FUNCTION: Builtin = builtin::WasmStringAsWtf8;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringAsWtf16 {
    pub _empty: u8,
}

impl WasmStringAsWtf16 {
    pub const FUNCTION: Builtin = builtin::WasmStringAsWtf16;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmAllocateDescriptorStruct {
    pub _empty: u8,
}

impl WasmAllocateDescriptorStruct {
    pub const FUNCTION: Builtin = builtin::WasmAllocateDescriptorStruct;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 48 },
        consumes: EffectDimensions { bits: 112 },
        bits: 3,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGetOwnProperty {
    pub _empty: u8,
}

impl WasmGetOwnProperty {
    pub const FUNCTION: Builtin = builtin::WasmGetOwnProperty;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoThrow as u8, _of: std::marker::PhantomData };

    /// Can allocate a HeapNumber when it encounters a MutableHeapNumber. This
    /// won't happen in practice, but can-allocate verification detects it.
    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 17 },
        consumes: EffectDimensions { bits: 100 },
        bits: 3,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRethrow {
    pub _empty: u8,
}

impl WasmRethrow {
    pub const FUNCTION: Builtin = builtin::WasmRethrow;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 64 },
        consumes: EffectDimensions { bits: 76 },
        bits: 4,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmThrowRef {
    pub _empty: u8,
}

impl WasmThrowRef {
    pub const FUNCTION: Builtin = builtin::WasmThrowRef;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMemoryGrow {
    pub _empty: u8,
}

impl WasmMemoryGrow {
    pub const FUNCTION: Builtin = builtin::WasmMemoryGrow;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 31 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringFromCodePoint {
    pub _empty: u8,
}

impl WasmStringFromCodePoint {
    pub const FUNCTION: Builtin = builtin::WasmStringFromCodePoint;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: 80, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringNewWtf8Array {
    pub _empty: u8,
}

impl WasmStringNewWtf8Array {
    pub const FUNCTION: Builtin = builtin::WasmStringNewWtf8Array;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoDeopt as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringNewWtf16Array {
    pub _empty: u8,
}

impl WasmStringNewWtf16Array {
    pub const FUNCTION: Builtin = builtin::WasmStringNewWtf16Array;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoDeopt as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringViewWtf8Slice {
    pub _empty: u8,
}

impl WasmStringViewWtf8Slice {
    pub const FUNCTION: Builtin = builtin::WasmStringViewWtf8Slice;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringViewWtf16Slice {
    pub _empty: u8,
}

impl WasmStringViewWtf16Slice {
    pub const FUNCTION: Builtin = builtin::WasmStringViewWtf16Slice;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringSliceShared {
    pub _empty: u8,
}

impl WasmStringSliceShared {
    pub const FUNCTION: Builtin = builtin::WasmStringSliceShared;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringEncodeWtf8Array {
    pub _empty: u8,
}

impl WasmStringEncodeWtf8Array {
    pub const FUNCTION: Builtin = builtin::WasmStringEncodeWtf8Array;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoDeopt as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 87 },
        consumes: EffectDimensions { bits: 109 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringToUtf8Array {
    pub _empty: u8,
}

impl WasmStringToUtf8Array {
    pub const FUNCTION: Builtin = builtin::WasmStringToUtf8Array;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoDeopt as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringEncodeWtf16Array {
    pub _empty: u8,
}

impl WasmStringEncodeWtf16Array {
    pub const FUNCTION: Builtin = builtin::WasmStringEncodeWtf16Array;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoDeopt as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 87 },
        consumes: EffectDimensions { bits: 109 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFloat64ToString {
    pub _empty: u8,
}

impl WasmFloat64ToString {
    pub const FUNCTION: Builtin = builtin::WasmFloat64ToString;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 16 },
        consumes: EffectDimensions { bits: 96 },
        bits: 2,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmIntToString {
    pub _empty: u8,
}

impl WasmIntToString {
    pub const FUNCTION: Builtin = builtin::WasmIntToString;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoDeopt as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringToDouble {
    pub _empty: u8,
}

impl WasmStringToDouble {
    pub const FUNCTION: Builtin = builtin::WasmStringToDouble;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: std::marker::PhantomData };

    /// Can flatten the string, causing allocation.
    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmAllocateFixedArray {
    pub _empty: u8,
}

impl WasmAllocateFixedArray {
    pub const FUNCTION: Builtin = builtin::WasmAllocateFixedArray;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };

    /// Returns an uninitialized array whose elements are filled by later
    /// initializing stores, so the allocation must stay anchored (as for
    /// WasmAllocateDescriptorStruct) and not float across a trap.
    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 48 },
        consumes: EffectDimensions { bits: 112 },
        bits: 3,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmThrow {
    pub _empty: u8,
}

impl WasmThrow {
    pub const FUNCTION: Builtin = builtin::WasmThrow;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmI32AtomicWait {
    pub _empty: u8,
}

impl WasmI32AtomicWait {
    pub const FUNCTION: Builtin = builtin::WasmI32AtomicWait;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmI64AtomicWait {
    pub _empty: u8,
}

impl WasmI64AtomicWait {
    pub const FUNCTION: Builtin = builtin::WasmI64AtomicWait;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmManagedObjectWait32 {
    pub _empty: u8,
}

impl WasmManagedObjectWait32 {
    pub const FUNCTION: Builtin = builtin::WasmManagedObjectWait32;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmManagedObjectWait64 {
    pub _empty: u8,
}

impl WasmManagedObjectWait64 {
    pub const FUNCTION: Builtin = builtin::WasmManagedObjectWait64;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmManagedObjectWaitRef {
    pub _empty: u8,
}

impl WasmManagedObjectWaitRef {
    pub const FUNCTION: Builtin = builtin::WasmManagedObjectWaitRef;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmWaitqueueNew {
    pub _empty: u8,
}

impl WasmWaitqueueNew {
    pub const FUNCTION: Builtin = builtin::WasmWaitqueueNew;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 16 },
        consumes: EffectDimensions { bits: 96 },
        bits: 3,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFunctionTableGet {
    pub _empty: u8,
}

impl WasmFunctionTableGet {
    pub const FUNCTION: Builtin = builtin::WasmFunctionTableGet;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTableSetFuncRef {
    pub _empty: u8,
}

impl WasmTableSetFuncRef {
    pub const FUNCTION: Builtin = builtin::WasmTableSetFuncRef;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTableSet {
    pub _empty: u8,
}

impl WasmTableSet {
    pub const FUNCTION: Builtin = builtin::WasmTableSet;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTableInit {
    pub _empty: u8,
}

impl WasmTableInit {
    pub const FUNCTION: Builtin = builtin::WasmTableInit;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTableCopy {
    pub _empty: u8,
}

impl WasmTableCopy {
    pub const FUNCTION: Builtin = builtin::WasmTableCopy;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTableGrow {
    pub _empty: u8,
}

impl WasmTableGrow {
    pub const FUNCTION: Builtin = builtin::WasmTableGrow;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 31 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTableFill {
    pub _empty: u8,
}

impl WasmTableFill {
    pub const FUNCTION: Builtin = builtin::WasmTableFill;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmArrayNewSegment {
    pub _empty: u8,
}

impl WasmArrayNewSegment {
    pub const FUNCTION: Builtin = builtin::WasmArrayNewSegment;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmArrayInitSegment {
    pub _empty: u8,
}

impl WasmArrayInitSegment {
    pub const FUNCTION: Builtin = builtin::WasmArrayInitSegment;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 87 },
        consumes: EffectDimensions { bits: 109 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringNewWtf8 {
    pub _empty: u8,
}

impl WasmStringNewWtf8 {
    pub const FUNCTION: Builtin = builtin::WasmStringNewWtf8;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoDeopt as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringNewWtf16 {
    pub _empty: u8,
}

impl WasmStringNewWtf16 {
    pub const FUNCTION: Builtin = builtin::WasmStringNewWtf16;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoDeopt as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringFromDataSegment {
    pub _empty: u8,
}

impl WasmStringFromDataSegment {
    pub const FUNCTION: Builtin = builtin::WasmStringFromDataSegment;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoDeopt as u8, _of: std::marker::PhantomData };

    /// No "CanReadMemory" because data segments are immutable.
    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringConst {
    pub _empty: u8,
}

impl WasmStringConst {
    pub const FUNCTION: Builtin = builtin::WasmStringConst;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: 96, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 17 },
        consumes: EffectDimensions { bits: 100 },
        bits: 2,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringMeasureUtf8 {
    pub _empty: u8,
}

impl WasmStringMeasureUtf8 {
    pub const FUNCTION: Builtin = builtin::WasmStringMeasureUtf8;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: std::marker::PhantomData };

    /// Can flatten the string, causing allocation.
    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringMeasureWtf8 {
    pub _empty: u8,
}

impl WasmStringMeasureWtf8 {
    pub const FUNCTION: Builtin = builtin::WasmStringMeasureWtf8;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: std::marker::PhantomData };

    /// Can flatten the string, causing allocation.
    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringEncodeWtf8 {
    pub _empty: u8,
}

impl WasmStringEncodeWtf8 {
    pub const FUNCTION: Builtin = builtin::WasmStringEncodeWtf8;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoDeopt as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringEncodeWtf16 {
    pub _empty: u8,
}

impl WasmStringEncodeWtf16 {
    pub const FUNCTION: Builtin = builtin::WasmStringEncodeWtf16;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoDeopt as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringIsUSVSequence {
    pub _empty: u8,
}

impl WasmStringIsUSVSequence {
    pub const FUNCTION: Builtin = builtin::WasmStringIsUSVSequence;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: std::marker::PhantomData };

    /// Can flatten the string, causing allocation.
    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringViewWtf8Advance {
    pub _empty: u8,
}

impl WasmStringViewWtf8Advance {
    pub const FUNCTION: Builtin = builtin::WasmStringViewWtf8Advance;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 3 },
        consumes: EffectDimensions { bits: 76 },
        bits: 0,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringViewWtf8Encode {
    pub _empty: u8,
}

impl WasmStringViewWtf8Encode {
    pub const FUNCTION: Builtin = builtin::WasmStringViewWtf8Encode;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoDeopt as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringViewWtf16Encode {
    pub _empty: u8,
}

impl WasmStringViewWtf16Encode {
    pub const FUNCTION: Builtin = builtin::WasmStringViewWtf16Encode;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoDeopt as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringViewWtf16GetCodeUnit {
    pub _empty: u8,
}

impl WasmStringViewWtf16GetCodeUnit {
    pub const FUNCTION: Builtin = builtin::WasmStringViewWtf16GetCodeUnit;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: 80, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringCodePointAt {
    pub _empty: u8,
}

impl WasmStringCodePointAt {
    pub const FUNCTION: Builtin = builtin::WasmStringCodePointAt;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: 80, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringAsIter {
    pub _empty: u8,
}

impl WasmStringAsIter {
    pub const FUNCTION: Builtin = builtin::WasmStringAsIter;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 16 },
        consumes: EffectDimensions { bits: 96 },
        bits: 3,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringViewIterNext {
    pub _empty: u8,
}

impl WasmStringViewIterNext {
    pub const FUNCTION: Builtin = builtin::WasmStringViewIterNext;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 23 },
        consumes: EffectDimensions { bits: 109 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringViewIterAdvance {
    pub _empty: u8,
}

impl WasmStringViewIterAdvance {
    pub const FUNCTION: Builtin = builtin::WasmStringViewIterAdvance;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: std::marker::PhantomData };

    /// Can flatten the string, causing allocation.
    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 23 },
        consumes: EffectDimensions { bits: 109 },
        bits: 6,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringViewIterRewind {
    pub _empty: u8,
}

impl WasmStringViewIterRewind {
    pub const FUNCTION: Builtin = builtin::WasmStringViewIterRewind;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: std::marker::PhantomData };

    /// Can flatten the string, causing allocation.
    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 23 },
        consumes: EffectDimensions { bits: 109 },
        bits: 6,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringViewIterSlice {
    pub _empty: u8,
}

impl WasmStringViewIterSlice {
    pub const FUNCTION: Builtin = builtin::WasmStringViewIterSlice;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringHash {
    pub _empty: u8,
}

impl WasmStringHash {
    pub const FUNCTION: Builtin = builtin::WasmStringHash;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 3 },
        consumes: EffectDimensions { bits: 76 },
        bits: 0,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowDataViewDetachedError {
    pub _empty: u8,
}

impl ThrowDataViewDetachedError {
    pub const FUNCTION: Builtin = builtin::ThrowDataViewDetachedError;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowDataViewOutOfBounds {
    pub _empty: u8,
}

impl ThrowDataViewOutOfBounds {
    pub const FUNCTION: Builtin = builtin::ThrowDataViewOutOfBounds;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowDataViewTypeError {
    pub _empty: u8,
}

impl ThrowDataViewTypeError {
    pub const FUNCTION: Builtin = builtin::ThrowDataViewTypeError;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowIndexOfCalledOnNull {
    pub _empty: u8,
}

impl ThrowIndexOfCalledOnNull {
    pub const FUNCTION: Builtin = builtin::ThrowIndexOfCalledOnNull;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoWrite as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowToLowerCaseCalledOnNull {
    pub _empty: u8,
}

impl ThrowToLowerCaseCalledOnNull {
    pub const FUNCTION: Builtin = builtin::ThrowToLowerCaseCalledOnNull;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoWrite as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFastApiCallTypeCheckAndUpdateIC {
    pub _empty: u8,
}

impl WasmFastApiCallTypeCheckAndUpdateIC {
    pub const FUNCTION: Builtin = builtin::WasmFastApiCallTypeCheckAndUpdateIC;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoWrite as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmPropagateException {
    pub _empty: u8,
}

impl WasmPropagateException {
    pub const FUNCTION: Builtin = builtin::WasmPropagateException;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFXResume {
    pub _empty: u8,
}

impl WasmFXResume {
    pub const FUNCTION: Builtin = builtin::WasmFXResume;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFXResumeThrow {
    pub _empty: u8,
}

impl WasmFXResumeThrow {
    pub const FUNCTION: Builtin = builtin::WasmFXResumeThrow;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFXResumeThrowRef {
    pub _empty: u8,
}

impl WasmFXResumeThrowRef {
    pub const FUNCTION: Builtin = builtin::WasmFXResumeThrowRef;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFXSuspend {
    pub _empty: u8,
}

impl WasmFXSuspend {
    pub const FUNCTION: Builtin = builtin::WasmFXSuspend;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFXSwitch {
    pub _empty: u8,
}

impl WasmFXSwitch {
    pub const FUNCTION: Builtin = builtin::WasmFXSwitch;

    pub const NEEDS_FRAME_STATE: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}
