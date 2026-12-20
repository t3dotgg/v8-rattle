// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/runtime-call-descriptors.h

use crate::opaque::{CanThrowTag, LazyDeoptOnThrowTag};
use crate::src::base::flags::{Flags, bitand_4};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::compiler::js_operator::JSWasmCallParameters;
use crate::src::compiler::linkage::{CallDescriptorFlag, Linkage};
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::turboshaft::builtin_call_descriptors::CollectArguments;
use crate::src::compiler::turboshaft::call_descriptors_util::{IndexTag, IndexTag0};
use crate::src::compiler::turboshaft::index::{OpIndex, OptionalV, V, VNumber};
use crate::src::compiler::turboshaft::operations::{EffectDimensions, OpEffects, TSCallDescriptor};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map::Map;
use crate::src::objects::name::Symbol;
use crate::src::objects::objects::Object;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::runtime::runtime::FunctionId;
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeDescriptor<Derived> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Derived>,
}

/// Default effects are can_call_anything to be as safe as possible. Individual
/// RuntimeCallDescriptor can declare their own kEffects fields with narrower
/// effects if desired.
pub const DESCRIPTOR_EFFECTS: OpEffects = OpEffects {
    produces: EffectDimensions { bits: 95 },
    consumes: EffectDimensions { bits: 111 },
    bits: 7,
    unused_padding_2: 0,
};

impl RuntimeDescriptor<RuntimeAbort> {
    #[inline]
    pub unsafe fn create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::get_runtime_call_descriptor(
            zone,
            RuntimeAbort::FUNCTION,
            actual_argument_count as i32,
            RuntimeAbort::PROPERTIES,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if RuntimeAbort::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false),
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if bitand_4::<OperatorProperty, u8>(RuntimeAbort::PROPERTIES, OperatorProperty::NoThrow).to_u8() != 0 {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            };
        TSCallDescriptor::create(
            descriptor,
            can_throw,
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl RuntimeDescriptor<ArrayIsArray> {
    #[inline]
    pub unsafe fn create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::get_runtime_call_descriptor(
            zone,
            ArrayIsArray::FUNCTION,
            actual_argument_count as i32,
            ArrayIsArray::PROPERTIES,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if ArrayIsArray::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false),
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if bitand_4::<OperatorProperty, u8>(ArrayIsArray::PROPERTIES, OperatorProperty::NoThrow).to_u8() != 0 {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            };
        TSCallDescriptor::create(
            descriptor,
            can_throw,
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl RuntimeDescriptor<DateCurrentTime> {
    #[inline]
    pub unsafe fn create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::get_runtime_call_descriptor(
            zone,
            DateCurrentTime::FUNCTION,
            actual_argument_count as i32,
            DateCurrentTime::PROPERTIES,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if DateCurrentTime::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false),
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if bitand_4::<OperatorProperty, u8>(DateCurrentTime::PROPERTIES, OperatorProperty::NoThrow).to_u8() != 0 {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            };
        TSCallDescriptor::create(
            descriptor,
            can_throw,
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl RuntimeDescriptor<HandleNoHeapWritesInterrupts> {
    #[inline]
    pub unsafe fn create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::get_runtime_call_descriptor(
            zone,
            HandleNoHeapWritesInterrupts::FUNCTION,
            actual_argument_count as i32,
            HandleNoHeapWritesInterrupts::PROPERTIES,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if HandleNoHeapWritesInterrupts::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false),
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if bitand_4::<OperatorProperty, u8>(HandleNoHeapWritesInterrupts::PROPERTIES, OperatorProperty::NoThrow)
                .to_u8()
                != 0
            {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            };
        TSCallDescriptor::create(
            descriptor,
            can_throw,
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl RuntimeDescriptor<RuntimeHasInPrototypeChain> {
    #[inline]
    pub unsafe fn create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::get_runtime_call_descriptor(
            zone,
            RuntimeHasInPrototypeChain::FUNCTION,
            actual_argument_count as i32,
            RuntimeHasInPrototypeChain::PROPERTIES,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if RuntimeHasInPrototypeChain::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false),
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if bitand_4::<OperatorProperty, u8>(RuntimeHasInPrototypeChain::PROPERTIES, OperatorProperty::NoThrow)
                .to_u8()
                != 0
            {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            };
        TSCallDescriptor::create(
            descriptor,
            can_throw,
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl RuntimeDescriptor<RuntimeMajorGCForCompilerTesting> {
    #[inline]
    pub unsafe fn create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::get_runtime_call_descriptor(
            zone,
            RuntimeMajorGCForCompilerTesting::FUNCTION,
            actual_argument_count as i32,
            RuntimeMajorGCForCompilerTesting::PROPERTIES,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if RuntimeMajorGCForCompilerTesting::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false),
        );
        let can_throw: StrongAlias<CanThrowTag, bool> = if bitand_4::<OperatorProperty, u8>(
            RuntimeMajorGCForCompilerTesting::PROPERTIES,
            OperatorProperty::NoThrow,
        )
        .to_u8()
            != 0
        {
            StrongAlias::<CanThrowTag, bool>::from_move(false)
        } else {
            StrongAlias::<CanThrowTag, bool>::from_move(true)
        };
        TSCallDescriptor::create(
            descriptor,
            can_throw,
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl RuntimeDescriptor<NewClosure> {
    #[inline]
    pub unsafe fn create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::get_runtime_call_descriptor(
            zone,
            NewClosure::FUNCTION,
            actual_argument_count as i32,
            NewClosure::PROPERTIES,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if NewClosure::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false),
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if bitand_4::<OperatorProperty, u8>(NewClosure::PROPERTIES, OperatorProperty::NoThrow).to_u8() != 0 {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            };
        TSCallDescriptor::create(
            descriptor,
            can_throw,
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl RuntimeDescriptor<PropagateException> {
    #[inline]
    pub unsafe fn create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::get_runtime_call_descriptor(
            zone,
            PropagateException::FUNCTION,
            actual_argument_count as i32,
            PropagateException::PROPERTIES,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if PropagateException::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false),
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if bitand_4::<OperatorProperty, u8>(PropagateException::PROPERTIES, OperatorProperty::NoThrow).to_u8() != 0
            {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            };
        TSCallDescriptor::create(
            descriptor,
            can_throw,
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl RuntimeDescriptor<RuntimeStackGuard> {
    #[inline]
    pub unsafe fn create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::get_runtime_call_descriptor(
            zone,
            RuntimeStackGuard::FUNCTION,
            actual_argument_count as i32,
            RuntimeStackGuard::PROPERTIES,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if RuntimeStackGuard::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false),
        );
        let can_throw: StrongAlias<CanThrowTag, bool> = if bitand_4::<OperatorProperty, u8>(
            RuntimeStackGuard::PROPERTIES,
            OperatorProperty::NoThrow,
        )
        .to_u8()
            != 0
        {
            StrongAlias::<CanThrowTag, bool>::from_move(false)
        } else {
            StrongAlias::<CanThrowTag, bool>::from_move(true)
        };
        TSCallDescriptor::create(
            descriptor,
            can_throw,
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl RuntimeDescriptor<StackGuardWithGap> {
    #[inline]
    pub unsafe fn create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::get_runtime_call_descriptor(
            zone,
            StackGuardWithGap::FUNCTION,
            actual_argument_count as i32,
            StackGuardWithGap::PROPERTIES,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if StackGuardWithGap::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false),
        );
        let can_throw: StrongAlias<CanThrowTag, bool> = if bitand_4::<OperatorProperty, u8>(
            StackGuardWithGap::PROPERTIES,
            OperatorProperty::NoThrow,
        )
        .to_u8()
            != 0
        {
            StrongAlias::<CanThrowTag, bool>::from_move(false)
        } else {
            StrongAlias::<CanThrowTag, bool>::from_move(true)
        };
        TSCallDescriptor::create(
            descriptor,
            can_throw,
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl RuntimeDescriptor<StringCharCodeAt> {
    #[inline]
    pub unsafe fn create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::get_runtime_call_descriptor(
            zone,
            StringCharCodeAt::FUNCTION,
            actual_argument_count as i32,
            StringCharCodeAt::PROPERTIES,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if StringCharCodeAt::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false),
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if bitand_4::<OperatorProperty, u8>(StringCharCodeAt::PROPERTIES, OperatorProperty::NoThrow).to_u8() != 0 {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            };
        TSCallDescriptor::create(
            descriptor,
            can_throw,
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl RuntimeDescriptor<StringToUpperCaseIntl> {
    #[inline]
    pub unsafe fn create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::get_runtime_call_descriptor(
            zone,
            StringToUpperCaseIntl::FUNCTION,
            actual_argument_count as i32,
            StringToUpperCaseIntl::PROPERTIES,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if StringToUpperCaseIntl::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false),
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if bitand_4::<OperatorProperty, u8>(StringToUpperCaseIntl::PROPERTIES, OperatorProperty::NoThrow).to_u8()
                != 0
            {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            };
        TSCallDescriptor::create(
            descriptor,
            can_throw,
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl RuntimeDescriptor<SymbolDescriptiveString> {
    #[inline]
    pub unsafe fn create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::get_runtime_call_descriptor(
            zone,
            SymbolDescriptiveString::FUNCTION,
            actual_argument_count as i32,
            SymbolDescriptiveString::PROPERTIES,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if SymbolDescriptiveString::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false),
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if bitand_4::<OperatorProperty, u8>(SymbolDescriptiveString::PROPERTIES, OperatorProperty::NoThrow).to_u8()
                != 0
            {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            };
        TSCallDescriptor::create(
            descriptor,
            can_throw,
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl RuntimeDescriptor<TerminateExecution> {
    #[inline]
    pub unsafe fn create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::get_runtime_call_descriptor(
            zone,
            TerminateExecution::FUNCTION,
            actual_argument_count as i32,
            TerminateExecution::PROPERTIES,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if TerminateExecution::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false),
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if bitand_4::<OperatorProperty, u8>(TerminateExecution::PROPERTIES, OperatorProperty::NoThrow).to_u8() != 0
            {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            };
        TSCallDescriptor::create(
            descriptor,
            can_throw,
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl RuntimeDescriptor<ThrowAccessedUninitializedVariable> {
    #[inline]
    pub unsafe fn create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::get_runtime_call_descriptor(
            zone,
            ThrowAccessedUninitializedVariable::FUNCTION,
            actual_argument_count as i32,
            ThrowAccessedUninitializedVariable::PROPERTIES,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if ThrowAccessedUninitializedVariable::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false),
        );
        let can_throw: StrongAlias<CanThrowTag, bool> = if bitand_4::<OperatorProperty, u8>(
            ThrowAccessedUninitializedVariable::PROPERTIES,
            OperatorProperty::NoThrow,
        )
        .to_u8()
            != 0
        {
            StrongAlias::<CanThrowTag, bool>::from_move(false)
        } else {
            StrongAlias::<CanThrowTag, bool>::from_move(true)
        };
        TSCallDescriptor::create(
            descriptor,
            can_throw,
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl RuntimeDescriptor<ThrowCalledNonCallable> {
    #[inline]
    pub unsafe fn create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::get_runtime_call_descriptor(
            zone,
            ThrowCalledNonCallable::FUNCTION,
            actual_argument_count as i32,
            ThrowCalledNonCallable::PROPERTIES,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if ThrowCalledNonCallable::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false),
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if bitand_4::<OperatorProperty, u8>(ThrowCalledNonCallable::PROPERTIES, OperatorProperty::NoThrow).to_u8()
                != 0
            {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            };
        TSCallDescriptor::create(
            descriptor,
            can_throw,
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl RuntimeDescriptor<ThrowConstructorReturnedNonObject> {
    #[inline]
    pub unsafe fn create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::get_runtime_call_descriptor(
            zone,
            ThrowConstructorReturnedNonObject::FUNCTION,
            actual_argument_count as i32,
            ThrowConstructorReturnedNonObject::PROPERTIES,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if ThrowConstructorReturnedNonObject::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false),
        );
        let can_throw: StrongAlias<CanThrowTag, bool> = if bitand_4::<OperatorProperty, u8>(
            ThrowConstructorReturnedNonObject::PROPERTIES,
            OperatorProperty::NoThrow,
        )
        .to_u8()
            != 0
        {
            StrongAlias::<CanThrowTag, bool>::from_move(false)
        } else {
            StrongAlias::<CanThrowTag, bool>::from_move(true)
        };
        TSCallDescriptor::create(
            descriptor,
            can_throw,
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl RuntimeDescriptor<ThrowInvalidStringLength> {
    #[inline]
    pub unsafe fn create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::get_runtime_call_descriptor(
            zone,
            ThrowInvalidStringLength::FUNCTION,
            actual_argument_count as i32,
            ThrowInvalidStringLength::PROPERTIES,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if ThrowInvalidStringLength::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false),
        );
        let can_throw: StrongAlias<CanThrowTag, bool> = if bitand_4::<OperatorProperty, u8>(
            ThrowInvalidStringLength::PROPERTIES,
            OperatorProperty::NoThrow,
        )
        .to_u8()
            != 0
        {
            StrongAlias::<CanThrowTag, bool>::from_move(false)
        } else {
            StrongAlias::<CanThrowTag, bool>::from_move(true)
        };
        TSCallDescriptor::create(
            descriptor,
            can_throw,
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl RuntimeDescriptor<ThrowNotSuperConstructor> {
    #[inline]
    pub unsafe fn create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::get_runtime_call_descriptor(
            zone,
            ThrowNotSuperConstructor::FUNCTION,
            actual_argument_count as i32,
            ThrowNotSuperConstructor::PROPERTIES,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if ThrowNotSuperConstructor::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false),
        );
        let can_throw: StrongAlias<CanThrowTag, bool> = if bitand_4::<OperatorProperty, u8>(
            ThrowNotSuperConstructor::PROPERTIES,
            OperatorProperty::NoThrow,
        )
        .to_u8()
            != 0
        {
            StrongAlias::<CanThrowTag, bool>::from_move(false)
        } else {
            StrongAlias::<CanThrowTag, bool>::from_move(true)
        };
        TSCallDescriptor::create(
            descriptor,
            can_throw,
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl RuntimeDescriptor<ThrowSuperAlreadyCalledError> {
    #[inline]
    pub unsafe fn create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::get_runtime_call_descriptor(
            zone,
            ThrowSuperAlreadyCalledError::FUNCTION,
            actual_argument_count as i32,
            ThrowSuperAlreadyCalledError::PROPERTIES,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if ThrowSuperAlreadyCalledError::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false),
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if bitand_4::<OperatorProperty, u8>(ThrowSuperAlreadyCalledError::PROPERTIES, OperatorProperty::NoThrow)
                .to_u8()
                != 0
            {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            };
        TSCallDescriptor::create(
            descriptor,
            can_throw,
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl RuntimeDescriptor<ThrowSuperNotCalled> {
    #[inline]
    pub unsafe fn create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::get_runtime_call_descriptor(
            zone,
            ThrowSuperNotCalled::FUNCTION,
            actual_argument_count as i32,
            ThrowSuperNotCalled::PROPERTIES,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if ThrowSuperNotCalled::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false),
        );
        let can_throw: StrongAlias<CanThrowTag, bool> = if bitand_4::<OperatorProperty, u8>(
            ThrowSuperNotCalled::PROPERTIES,
            OperatorProperty::NoThrow,
        )
        .to_u8()
            != 0
        {
            StrongAlias::<CanThrowTag, bool>::from_move(false)
        } else {
            StrongAlias::<CanThrowTag, bool>::from_move(true)
        };
        TSCallDescriptor::create(
            descriptor,
            can_throw,
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl RuntimeDescriptor<RuntimeTransitionElementsKind> {
    #[inline]
    pub unsafe fn create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::get_runtime_call_descriptor(
            zone,
            RuntimeTransitionElementsKind::FUNCTION,
            actual_argument_count as i32,
            RuntimeTransitionElementsKind::PROPERTIES,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if RuntimeTransitionElementsKind::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false),
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if bitand_4::<OperatorProperty, u8>(RuntimeTransitionElementsKind::PROPERTIES, OperatorProperty::NoThrow)
                .to_u8()
                != 0
            {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            };
        TSCallDescriptor::create(
            descriptor,
            can_throw,
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl RuntimeDescriptor<TryMigrateInstance> {
    #[inline]
    pub unsafe fn create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::get_runtime_call_descriptor(
            zone,
            TryMigrateInstance::FUNCTION,
            actual_argument_count as i32,
            TryMigrateInstance::PROPERTIES,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if TryMigrateInstance::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false),
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if bitand_4::<OperatorProperty, u8>(TryMigrateInstance::PROPERTIES, OperatorProperty::NoThrow).to_u8() != 0
            {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            };
        TSCallDescriptor::create(
            descriptor,
            can_throw,
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl RuntimeDescriptor<TryMigrateInstanceAndMarkMapAsMigrationTarget> {
    #[inline]
    pub unsafe fn create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::get_runtime_call_descriptor(
            zone,
            TryMigrateInstanceAndMarkMapAsMigrationTarget::FUNCTION,
            actual_argument_count as i32,
            TryMigrateInstanceAndMarkMapAsMigrationTarget::PROPERTIES,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if TryMigrateInstanceAndMarkMapAsMigrationTarget::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false),
        );
        let can_throw: StrongAlias<CanThrowTag, bool> = if bitand_4::<OperatorProperty, u8>(
            TryMigrateInstanceAndMarkMapAsMigrationTarget::PROPERTIES,
            OperatorProperty::NoThrow,
        )
        .to_u8()
            != 0
        {
            StrongAlias::<CanThrowTag, bool>::from_move(false)
        } else {
            StrongAlias::<CanThrowTag, bool>::from_move(true)
        };
        TSCallDescriptor::create(
            descriptor,
            can_throw,
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl RuntimeDescriptor<WasmExternConvertAny> {
    #[inline]
    pub unsafe fn create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::get_runtime_call_descriptor(
            zone,
            WasmExternConvertAny::FUNCTION,
            actual_argument_count as i32,
            WasmExternConvertAny::PROPERTIES,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                if WasmExternConvertAny::CAN_TRIGGER_LAZY_DEOPT && caller_can_deopt {
                    CallDescriptorFlag::NeedsFrameState
                } else {
                    CallDescriptorFlag::NoFlags
                },
            ),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false),
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if bitand_4::<OperatorProperty, u8>(WasmExternConvertAny::PROPERTIES, OperatorProperty::NoThrow).to_u8()
                != 0
            {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            };
        TSCallDescriptor::create(
            descriptor,
            can_throw,
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeAbort {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbortArguments {
    pub message_or_message_id: V<Smi>,
}

impl AbortArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).message_or_message_id, args, must_be_nullopt, tag);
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

impl RuntimeAbort {
    pub const FUNCTION: FunctionId = FunctionId::Abort;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: 96, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeBigIntUnaryOp {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntUnaryOpArguments {
    pub x: V<BigInt>,
    pub opcode: V<Smi>,
}

impl BigIntUnaryOpArguments {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).x, args, must_be_nullopt, tag);
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_smi(this, (*this).opcode, args, must_be_nullopt, tag);
    }
}

impl RuntimeBigIntUnaryOp {
    pub const FUNCTION: FunctionId = FunctionId::BigIntUnaryOp;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: 96, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateCurrentTime {
    pub _empty: u8,
}

impl DateCurrentTime {
    pub const FUNCTION: FunctionId = FunctionId::DateCurrentTime;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: 96, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeStackGuard {
    pub _empty: u8,
}

impl RuntimeStackGuard {
    pub const FUNCTION: FunctionId = FunctionId::StackGuard;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    /// TODO(nicohartmann@): Verify this.
    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackGuardWithGap {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackGuardWithGapArguments {
    pub gap: V<Smi>,
}

impl StackGuardWithGapArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).gap, args, must_be_nullopt, tag);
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

impl StackGuardWithGap {
    pub const FUNCTION: FunctionId = FunctionId::StackGuardWithGap;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    /// TODO(nicohartmann@): Verify this.
    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HandleNoHeapWritesInterrupts {
    pub _empty: u8,
}

impl HandleNoHeapWritesInterrupts {
    pub const FUNCTION: FunctionId = FunctionId::HandleNoHeapWritesInterrupts;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoWrite as u8, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateException {
    pub _empty: u8,
}

impl PropagateException {
    pub const FUNCTION: FunctionId = FunctionId::PropagateException;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReThrow {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReThrowArguments {
    pub exception: V<Object>,
}

impl ReThrowArguments {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).exception, args, must_be_nullopt, tag);
    }
}

impl ReThrow {
    pub const FUNCTION: FunctionId = FunctionId::ReThrow;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoThrow as u8, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringCharCodeAt {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringCharCodeAtArguments {
    pub string: V<String>,
    pub index: VNumber,
}

impl StringCharCodeAtArguments {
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
        Self::collect_arguments_impl_number(this, (*this).index, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_number(
        this: *const Self,
        arg: VNumber,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}

impl StringCharCodeAt {
    pub const FUNCTION: FunctionId = FunctionId::StringCharCodeAt;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: 96, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringToUpperCaseIntl {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringToUpperCaseIntlArguments {
    pub string: V<String>,
}

impl StringToUpperCaseIntlArguments {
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

impl StringToUpperCaseIntl {
    pub const FUNCTION: FunctionId = FunctionId::StringToUpperCaseIntl;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: 28, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SymbolDescriptiveString {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SymbolDescriptiveStringArguments {
    pub symbol: V<Symbol>,
}

impl SymbolDescriptiveStringArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).symbol, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<Symbol>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}

impl SymbolDescriptiveString {
    pub const FUNCTION: FunctionId = FunctionId::SymbolDescriptiveString;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoDeopt as u8, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TerminateExecution {
    pub _empty: u8,
}

impl TerminateExecution {
    pub const FUNCTION: FunctionId = FunctionId::TerminateExecution;

    /// Termination never resumes in JS, and Isolate::Throw does not walk frames
    /// to construct a message for termination exceptions.
    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoDeopt as u8, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeTransitionElementsKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionElementsKindArguments {
    pub object: V<HeapObject>,
    pub target_map: V<Map>,
}

impl TransitionElementsKindArguments {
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
        arg: V<HeapObject>,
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
        Self::collect_arguments_impl_map(this, (*this).target_map, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl_map(
        this: *const Self,
        arg: V<Map>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}

impl RuntimeTransitionElementsKind {
    pub const FUNCTION: FunctionId = FunctionId::TransitionElementsKind;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: 96, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryMigrateInstance {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryMigrateInstanceArguments {
    pub heap_object: V<HeapObject>,
}

impl TryMigrateInstanceArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).heap_object, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<HeapObject>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}

impl TryMigrateInstance {
    pub const FUNCTION: FunctionId = FunctionId::TryMigrateInstance;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: 96, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryMigrateInstanceAndMarkMapAsMigrationTarget {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryMigrateInstanceAndMarkMapAsMigrationTargetArguments {
    pub heap_object: V<HeapObject>,
}

impl TryMigrateInstanceAndMarkMapAsMigrationTargetArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).heap_object, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_impl(
        this: *const Self,
        arg: V<HeapObject>,
        args: *mut SmallVector<OpIndex, 8>,
        p3: bool,
        p4: IndexTag0,
    ) {
        <SmallVector<OpIndex, 8>>::push_back(args, arg.base);
    }
}

impl TryMigrateInstanceAndMarkMapAsMigrationTarget {
    pub const FUNCTION: FunctionId = FunctionId::TryMigrateInstanceAndMarkMapAsMigrationTarget;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: 96, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowAccessedUninitializedVariable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowAccessedUninitializedVariableArguments {
    pub object: V<Object>,
}

impl ThrowAccessedUninitializedVariableArguments {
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

impl ThrowAccessedUninitializedVariable {
    pub const FUNCTION: FunctionId = FunctionId::ThrowAccessedUninitializedVariable;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowConstructorReturnedNonObject {
    pub _empty: u8,
}

impl ThrowConstructorReturnedNonObject {
    pub const FUNCTION: FunctionId = FunctionId::ThrowConstructorReturnedNonObject;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowNotSuperConstructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowNotSuperConstructorArguments {
    pub constructor: V<Object>,
    pub function: V<Object>,
}

impl ThrowNotSuperConstructorArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).constructor, args, must_be_nullopt, tag);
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
        Self::collect_arguments_impl_2(this, (*this).function, args, must_be_nullopt, tag);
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

impl ThrowNotSuperConstructor {
    pub const FUNCTION: FunctionId = FunctionId::ThrowNotSuperConstructor;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowSuperAlreadyCalledError {
    pub _empty: u8,
}

impl ThrowSuperAlreadyCalledError {
    pub const FUNCTION: FunctionId = FunctionId::ThrowSuperAlreadyCalledError;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowSuperNotCalled {
    pub _empty: u8,
}

impl ThrowSuperNotCalled {
    pub const FUNCTION: FunctionId = FunctionId::ThrowSuperNotCalled;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowCalledNonCallable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowCalledNonCallableArguments {
    pub value: V<Object>,
}

impl ThrowCalledNonCallableArguments {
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
    }
}

impl ThrowCalledNonCallable {
    pub const FUNCTION: FunctionId = FunctionId::ThrowCalledNonCallable;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowInvalidStringLength {
    pub _empty: u8,
}

impl ThrowInvalidStringLength {
    pub const FUNCTION: FunctionId = FunctionId::ThrowInvalidStringLength;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowTypeError {
    pub _empty: u8,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowTypeErrorArguments {
    pub template_index: V<Smi>,
    pub arg0: OptionalV<Object>,
    pub arg1: OptionalV<Object>,
    pub arg2: OptionalV<Object>,
}

#[cfg(feature = "unittests")]
impl ThrowTypeErrorArguments {
    #[inline]
    pub unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        Self::collect_arguments_impl(this, (*this).template_index, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_2(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::collect_arguments_impl_object(this, (*this).arg0, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_3(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<2>,
    ) {
        Self::collect_arguments_impl_object_2(this, (*this).arg1, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn collect_arguments_4(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<3>,
    ) {
        Self::collect_arguments_impl_object_3(this, (*this).arg2, args, must_be_nullopt, tag);
    }
}

impl ThrowTypeError {
    pub const FUNCTION: FunctionId = FunctionId::ThrowTypeError;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewClosure {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewClosureArguments {
    pub shared_function_info: V<SharedFunctionInfo>,
    pub feedback_cell: V<FeedbackCell>,
}

impl NewClosureArguments {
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

impl NewClosure {
    pub const FUNCTION: FunctionId = FunctionId::NewClosure;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoThrow as u8, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeHasInPrototypeChain {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HasInPrototypeChainArguments {
    pub object: V<Object>,
    pub prototype: V<Object>,
}

impl HasInPrototypeChainArguments {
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
        Self::collect_arguments_impl_2(this, (*this).prototype, args, must_be_nullopt, tag);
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

impl RuntimeHasInPrototypeChain {
    pub const FUNCTION: FunctionId = FunctionId::HasInPrototypeChain;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeMajorGCForCompilerTesting {
    pub _empty: u8,
}

impl RuntimeMajorGCForCompilerTesting {
    pub const FUNCTION: FunctionId = FunctionId::MajorGCForCompilerTesting;

    /// A GC never triggers a lazy deoptimization for the topmost optimized
    /// frame.
    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Foldable as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 16 },
        consumes: EffectDimensions { bits: 32 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayIsArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayIsArrayArguments {
    pub input: V<Object>,
}

impl ArrayIsArrayArguments {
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

impl ArrayIsArray {
    pub const FUNCTION: FunctionId = FunctionId::ArrayIsArray;

    /// TODO(dmercadier): check if this can really lazy deopt.
    pub const CAN_TRIGGER_LAZY_DEOPT: bool = true;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::NoProperties as u8, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmExternConvertAny {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmExternConvertAnyArguments {
    pub object: V<Object>,
}

impl WasmExternConvertAnyArguments {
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

impl WasmExternConvertAny {
    pub const FUNCTION: FunctionId = FunctionId::WasmExternConvertAny;

    pub const CAN_TRIGGER_LAZY_DEOPT: bool = false;

    pub const PROPERTIES: Flags<OperatorProperty, u8> =
        Flags::<OperatorProperty, u8, u8> { mask: OperatorProperty::Eliminatable as u8, _of: std::marker::PhantomData };

    pub const EFFECTS: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 21 },
        consumes: EffectDimensions { bits: 101 },
        bits: 7,
        unused_padding_2: 0,
    };
}

pub trait Create: Sized {
    unsafe fn create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor;
}

pub trait Create_2: Sized {
    unsafe fn create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor;
}

impl Create for RuntimeDescriptor<RuntimeAbort> {
    #[inline(always)]
    unsafe fn create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        RuntimeDescriptor::<RuntimeAbort>::create(actual_argument_count, zone, lazy_deopt_on_throw, caller_can_deopt)
    }
}

impl Create for RuntimeDescriptor<ArrayIsArray> {
    #[inline(always)]
    unsafe fn create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        RuntimeDescriptor::<ArrayIsArray>::create(actual_argument_count, zone, lazy_deopt_on_throw, caller_can_deopt)
    }
}

#[cfg(feature = "builtins")]
impl Create for RuntimeDescriptor<RuntimeBigIntUnaryOp> {
    #[inline(always)]
    unsafe fn create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        RuntimeDescriptor::<RuntimeBigIntUnaryOp>::create(
            actual_argument_count,
            zone,
            lazy_deopt_on_throw,
            caller_can_deopt,
        )
    }
}

impl Create_2 for RuntimeDescriptor<DateCurrentTime> {
    #[inline(always)]
    unsafe fn create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        RuntimeDescriptor::<DateCurrentTime>::create(actual_argument_count, zone, lazy_deopt_on_throw, caller_can_deopt)
    }
}

impl Create_2 for RuntimeDescriptor<HandleNoHeapWritesInterrupts> {
    #[inline(always)]
    unsafe fn create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        RuntimeDescriptor::<HandleNoHeapWritesInterrupts>::create(
            actual_argument_count,
            zone,
            lazy_deopt_on_throw,
            caller_can_deopt,
        )
    }
}

impl Create for RuntimeDescriptor<RuntimeHasInPrototypeChain> {
    #[inline(always)]
    unsafe fn create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        RuntimeDescriptor::<RuntimeHasInPrototypeChain>::create(
            actual_argument_count,
            zone,
            lazy_deopt_on_throw,
            caller_can_deopt,
        )
    }
}

impl Create for RuntimeDescriptor<NewClosure> {
    #[inline(always)]
    unsafe fn create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        RuntimeDescriptor::<NewClosure>::create(actual_argument_count, zone, lazy_deopt_on_throw, caller_can_deopt)
    }
}

impl Create_2 for RuntimeDescriptor<PropagateException> {
    #[inline(always)]
    unsafe fn create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        RuntimeDescriptor::<PropagateException>::create(
            actual_argument_count,
            zone,
            lazy_deopt_on_throw,
            caller_can_deopt,
        )
    }
}

#[cfg(feature = "builtins")]
impl Create for RuntimeDescriptor<ReThrow> {
    #[inline(always)]
    unsafe fn create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        RuntimeDescriptor::<ReThrow>::create(actual_argument_count, zone, lazy_deopt_on_throw, caller_can_deopt)
    }
}

impl Create_2 for RuntimeDescriptor<RuntimeStackGuard> {
    #[inline(always)]
    unsafe fn create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        RuntimeDescriptor::<RuntimeStackGuard>::create(
            actual_argument_count,
            zone,
            lazy_deopt_on_throw,
            caller_can_deopt,
        )
    }
}

impl Create for RuntimeDescriptor<StackGuardWithGap> {
    #[inline(always)]
    unsafe fn create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        RuntimeDescriptor::<StackGuardWithGap>::create(
            actual_argument_count,
            zone,
            lazy_deopt_on_throw,
            caller_can_deopt,
        )
    }
}

impl Create for RuntimeDescriptor<StringCharCodeAt> {
    #[inline(always)]
    unsafe fn create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        RuntimeDescriptor::<StringCharCodeAt>::create(
            actual_argument_count,
            zone,
            lazy_deopt_on_throw,
            caller_can_deopt,
        )
    }
}

impl Create for RuntimeDescriptor<StringToUpperCaseIntl> {
    #[inline(always)]
    unsafe fn create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        RuntimeDescriptor::<StringToUpperCaseIntl>::create(
            actual_argument_count,
            zone,
            lazy_deopt_on_throw,
            caller_can_deopt,
        )
    }
}

impl Create for RuntimeDescriptor<SymbolDescriptiveString> {
    #[inline(always)]
    unsafe fn create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        RuntimeDescriptor::<SymbolDescriptiveString>::create(
            actual_argument_count,
            zone,
            lazy_deopt_on_throw,
            caller_can_deopt,
        )
    }
}

impl Create_2 for RuntimeDescriptor<TerminateExecution> {
    #[inline(always)]
    unsafe fn create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        RuntimeDescriptor::<TerminateExecution>::create(
            actual_argument_count,
            zone,
            lazy_deopt_on_throw,
            caller_can_deopt,
        )
    }
}

impl Create for RuntimeDescriptor<ThrowAccessedUninitializedVariable> {
    #[inline(always)]
    unsafe fn create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        RuntimeDescriptor::<ThrowAccessedUninitializedVariable>::create(
            actual_argument_count,
            zone,
            lazy_deopt_on_throw,
            caller_can_deopt,
        )
    }
}

impl Create for RuntimeDescriptor<ThrowCalledNonCallable> {
    #[inline(always)]
    unsafe fn create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        RuntimeDescriptor::<ThrowCalledNonCallable>::create(
            actual_argument_count,
            zone,
            lazy_deopt_on_throw,
            caller_can_deopt,
        )
    }
}

impl Create_2 for RuntimeDescriptor<ThrowConstructorReturnedNonObject> {
    #[inline(always)]
    unsafe fn create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        RuntimeDescriptor::<ThrowConstructorReturnedNonObject>::create(
            actual_argument_count,
            zone,
            lazy_deopt_on_throw,
            caller_can_deopt,
        )
    }
}

impl Create_2 for RuntimeDescriptor<ThrowInvalidStringLength> {
    #[inline(always)]
    unsafe fn create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        RuntimeDescriptor::<ThrowInvalidStringLength>::create(
            actual_argument_count,
            zone,
            lazy_deopt_on_throw,
            caller_can_deopt,
        )
    }
}

impl Create for RuntimeDescriptor<ThrowNotSuperConstructor> {
    #[inline(always)]
    unsafe fn create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        RuntimeDescriptor::<ThrowNotSuperConstructor>::create(
            actual_argument_count,
            zone,
            lazy_deopt_on_throw,
            caller_can_deopt,
        )
    }
}

impl Create_2 for RuntimeDescriptor<ThrowSuperAlreadyCalledError> {
    #[inline(always)]
    unsafe fn create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        RuntimeDescriptor::<ThrowSuperAlreadyCalledError>::create(
            actual_argument_count,
            zone,
            lazy_deopt_on_throw,
            caller_can_deopt,
        )
    }
}

impl Create_2 for RuntimeDescriptor<ThrowSuperNotCalled> {
    #[inline(always)]
    unsafe fn create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        RuntimeDescriptor::<ThrowSuperNotCalled>::create(
            actual_argument_count,
            zone,
            lazy_deopt_on_throw,
            caller_can_deopt,
        )
    }
}

#[cfg(feature = "unittests")]
impl Create for RuntimeDescriptor<ThrowTypeError> {
    #[inline(always)]
    unsafe fn create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        RuntimeDescriptor::<ThrowTypeError>::create(actual_argument_count, zone, lazy_deopt_on_throw, caller_can_deopt)
    }
}

impl Create for RuntimeDescriptor<RuntimeTransitionElementsKind> {
    #[inline(always)]
    unsafe fn create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        RuntimeDescriptor::<RuntimeTransitionElementsKind>::create(
            actual_argument_count,
            zone,
            lazy_deopt_on_throw,
            caller_can_deopt,
        )
    }
}

impl Create for RuntimeDescriptor<TryMigrateInstance> {
    #[inline(always)]
    unsafe fn create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        RuntimeDescriptor::<TryMigrateInstance>::create(
            actual_argument_count,
            zone,
            lazy_deopt_on_throw,
            caller_can_deopt,
        )
    }
}

impl Create for RuntimeDescriptor<TryMigrateInstanceAndMarkMapAsMigrationTarget> {
    #[inline(always)]
    unsafe fn create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        RuntimeDescriptor::<TryMigrateInstanceAndMarkMapAsMigrationTarget>::create(
            actual_argument_count,
            zone,
            lazy_deopt_on_throw,
            caller_can_deopt,
        )
    }
}

impl CollectArguments for AbortArguments {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        AbortArguments::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

#[cfg(feature = "builtins")]
impl CollectArguments for BigIntUnaryOpArguments {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        BigIntUnaryOpArguments::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for StackGuardWithGapArguments {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        StackGuardWithGapArguments::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

#[cfg(feature = "builtins")]
impl CollectArguments for ReThrowArguments {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        ReThrowArguments::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for StringCharCodeAtArguments {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        StringCharCodeAtArguments::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for StringToUpperCaseIntlArguments {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        StringToUpperCaseIntlArguments::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for SymbolDescriptiveStringArguments {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        SymbolDescriptiveStringArguments::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for TransitionElementsKindArguments {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        TransitionElementsKindArguments::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for TryMigrateInstanceArguments {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        TryMigrateInstanceArguments::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for TryMigrateInstanceAndMarkMapAsMigrationTargetArguments {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        TryMigrateInstanceAndMarkMapAsMigrationTargetArguments::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for ThrowAccessedUninitializedVariableArguments {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        ThrowAccessedUninitializedVariableArguments::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for ThrowNotSuperConstructorArguments {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        ThrowNotSuperConstructorArguments::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for ThrowCalledNonCallableArguments {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        ThrowCalledNonCallableArguments::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

#[cfg(feature = "unittests")]
impl CollectArguments for ThrowTypeErrorArguments {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        ThrowTypeErrorArguments::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for NewClosureArguments {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        NewClosureArguments::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for HasInPrototypeChainArguments {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        HasInPrototypeChainArguments::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for ArrayIsArrayArguments {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        ArrayIsArrayArguments::collect_arguments(this, args, must_be_nullopt, tag)
    }
}

impl CollectArguments for WasmExternConvertAnyArguments {
    #[inline(always)]
    unsafe fn collect_arguments(
        this: *const Self,
        args: *mut SmallVector<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag0,
    ) {
        WasmExternConvertAnyArguments::collect_arguments(this, args, must_be_nullopt, tag)
    }
}
