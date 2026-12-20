// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/runtime-call-descriptors.h

use crate::src::base::small_vector::SmallVector_OpIndex_8;
use crate::src::base::strong_alias::{CanThrow, LazyDeoptOnThrow};
use crate::src::compiler::js_operator::JSWasmCallParameters;
use crate::src::compiler::linkage::{CallDescriptor, Linkage};
use crate::src::compiler::operator::Operator;
use crate::src::compiler::turboshaft::call_descriptors_util::{IndexTag_0, IndexTag_1, IndexTag_2, IndexTag_3};
use crate::src::compiler::turboshaft::index::{
    V_BigInt, V_FeedbackCell, V_HeapObject, V_Map, V_Number, V_Object, V_SharedFunctionInfo, V_Smi, V_String_, V_Symbol,
};
use crate::src::compiler::turboshaft::operations::{EffectDimensions, OpEffects, TSCallDescriptor};
use crate::src::copies::base::flags::{Flags_Property_u8, base_Flags_Flag_u32_e813d, op_and_Flags_Property_u8_ref_Property};
use crate::src::runtime::runtime::{Runtime, Runtime_FunctionId};
use crate::src::zone::zone::Zone;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::compiler::turboshaft::index::OptionalV_Object;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_Descriptor_Abort {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_Descriptor_ArrayIsArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_Descriptor_DateCurrentTime {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_Descriptor_HandleNoHeapWritesInterrupts {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_Descriptor_HasInPrototypeChain {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_Descriptor_MajorGCForCompilerTesting {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_Descriptor_NewClosure {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_Descriptor_PropagateException {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_Descriptor_StackGuard {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_Descriptor_StackGuardWithGap {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_Descriptor_StringCharCodeAt {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_Descriptor_StringToUpperCaseIntl {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_Descriptor_SymbolDescriptiveString {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_Descriptor_TerminateExecution {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_Descriptor_dfa6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_Descriptor_ThrowCalledNonCallable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_Descriptor_f1cc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_Descriptor_ThrowInvalidStringLength {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_Descriptor_ThrowNotSuperConstructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_Descriptor_ThrowSuperAlreadyCalledError {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_Descriptor_ThrowSuperNotCalled {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_Descriptor_TransitionElementsKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_Descriptor_TryMigrateInstance {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_Descriptor_4a9c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_Descriptor_WasmExternConvertAny {
    pub _empty: u8,
}

impl runtime_Descriptor_Abort {
    // Default effects are CanCallAnything to be as safe as possible. Individual
    // RuntimeCallDescriptor can declare their own kEffects fields with narrower
    // effects if desired.
    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

impl runtime_Descriptor_ArrayIsArray {
    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

impl runtime_Descriptor_DateCurrentTime {
    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

impl runtime_Descriptor_HandleNoHeapWritesInterrupts {
    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

impl runtime_Descriptor_HasInPrototypeChain {
    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

impl runtime_Descriptor_NewClosure {
    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

impl runtime_Descriptor_PropagateException {
    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

impl runtime_Descriptor_StackGuard {
    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

impl runtime_Descriptor_StackGuardWithGap {
    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

impl runtime_Descriptor_StringCharCodeAt {
    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

impl runtime_Descriptor_StringToUpperCaseIntl {
    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

impl runtime_Descriptor_SymbolDescriptiveString {
    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

impl runtime_Descriptor_TerminateExecution {
    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

impl runtime_Descriptor_dfa6 {
    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

impl runtime_Descriptor_ThrowCalledNonCallable {
    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

impl runtime_Descriptor_f1cc {
    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

impl runtime_Descriptor_ThrowInvalidStringLength {
    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

impl runtime_Descriptor_ThrowNotSuperConstructor {
    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

impl runtime_Descriptor_ThrowSuperAlreadyCalledError {
    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

impl runtime_Descriptor_ThrowSuperNotCalled {
    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

impl runtime_Descriptor_TransitionElementsKind {
    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

impl runtime_Descriptor_TryMigrateInstance {
    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

impl runtime_Descriptor_4a9c {
    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

impl runtime_Descriptor_Abort {
    #[inline]
    pub unsafe fn Create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::GetRuntimeCallDescriptor(
            zone,
            runtime_Abort::kFunction,
            actual_argument_count as i32,
            runtime_Abort::kProperties,
            base_Flags_Flag_u32_e813d::new_Flag(if runtime_Abort::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            LazyDeoptOnThrow::new(false),
        );
        let can_throw: CanThrow =
            if op_and_Flags_Property_u8_ref_Property(runtime_Abort::kProperties, Operator::kNoThrow).to_u8() != 0 {
                CanThrow::new(false)
            } else {
                CanThrow::new(true)
            };
        TSCallDescriptor::Create(
            descriptor,
            can_throw,
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl runtime_Descriptor_ArrayIsArray {
    #[inline]
    pub unsafe fn Create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::GetRuntimeCallDescriptor(
            zone,
            runtime_ArrayIsArray::kFunction,
            actual_argument_count as i32,
            runtime_ArrayIsArray::kProperties,
            base_Flags_Flag_u32_e813d::new_Flag(if runtime_ArrayIsArray::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            LazyDeoptOnThrow::new(false),
        );
        let can_throw: CanThrow = if op_and_Flags_Property_u8_ref_Property(
            runtime_ArrayIsArray::kProperties,
            Operator::kNoThrow,
        )
        .to_u8()
            != 0
        {
            CanThrow::new(false)
        } else {
            CanThrow::new(true)
        };
        TSCallDescriptor::Create(
            descriptor,
            can_throw,
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl runtime_Descriptor_DateCurrentTime {
    #[inline]
    pub unsafe fn Create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::GetRuntimeCallDescriptor(
            zone,
            runtime_DateCurrentTime::kFunction,
            actual_argument_count as i32,
            runtime_DateCurrentTime::kProperties,
            base_Flags_Flag_u32_e813d::new_Flag(if runtime_DateCurrentTime::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            LazyDeoptOnThrow::new(false),
        );
        let can_throw: CanThrow =
            if op_and_Flags_Property_u8_ref_Property(runtime_DateCurrentTime::kProperties, Operator::kNoThrow).to_u8()
                != 0
            {
                CanThrow::new(false)
            } else {
                CanThrow::new(true)
            };
        TSCallDescriptor::Create(
            descriptor,
            can_throw,
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl runtime_Descriptor_HandleNoHeapWritesInterrupts {
    #[inline]
    pub unsafe fn Create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::GetRuntimeCallDescriptor(
            zone,
            runtime_HandleNoHeapWritesInterrupts::kFunction,
            actual_argument_count as i32,
            runtime_HandleNoHeapWritesInterrupts::kProperties,
            base_Flags_Flag_u32_e813d::new_Flag(
                if runtime_HandleNoHeapWritesInterrupts::kCanTriggerLazyDeopt && caller_can_deopt {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            LazyDeoptOnThrow::new(false),
        );
        let can_throw: CanThrow = if op_and_Flags_Property_u8_ref_Property(
            runtime_HandleNoHeapWritesInterrupts::kProperties,
            Operator::kNoThrow,
        )
        .to_u8()
            != 0
        {
            CanThrow::new(false)
        } else {
            CanThrow::new(true)
        };
        TSCallDescriptor::Create(
            descriptor,
            can_throw,
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl runtime_Descriptor_HasInPrototypeChain {
    #[inline]
    pub unsafe fn Create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::GetRuntimeCallDescriptor(
            zone,
            runtime_HasInPrototypeChain::kFunction,
            actual_argument_count as i32,
            runtime_HasInPrototypeChain::kProperties,
            base_Flags_Flag_u32_e813d::new_Flag(
                if runtime_HasInPrototypeChain::kCanTriggerLazyDeopt && caller_can_deopt {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            LazyDeoptOnThrow::new(false),
        );
        let can_throw: CanThrow =
            if op_and_Flags_Property_u8_ref_Property(runtime_HasInPrototypeChain::kProperties, Operator::kNoThrow)
                .to_u8()
                != 0
            {
                CanThrow::new(false)
            } else {
                CanThrow::new(true)
            };
        TSCallDescriptor::Create(
            descriptor,
            can_throw,
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl runtime_Descriptor_MajorGCForCompilerTesting {
    #[inline]
    pub unsafe fn Create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::GetRuntimeCallDescriptor(
            zone,
            runtime_MajorGCForCompilerTesting::kFunction,
            actual_argument_count as i32,
            runtime_MajorGCForCompilerTesting::kProperties,
            base_Flags_Flag_u32_e813d::new_Flag(
                if runtime_MajorGCForCompilerTesting::kCanTriggerLazyDeopt && caller_can_deopt {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            LazyDeoptOnThrow::new(false),
        );
        let can_throw: CanThrow = if op_and_Flags_Property_u8_ref_Property(
            runtime_MajorGCForCompilerTesting::kProperties,
            Operator::kNoThrow,
        )
        .to_u8()
            != 0
        {
            CanThrow::new(false)
        } else {
            CanThrow::new(true)
        };
        TSCallDescriptor::Create(
            descriptor,
            can_throw,
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl runtime_Descriptor_NewClosure {
    #[inline]
    pub unsafe fn Create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::GetRuntimeCallDescriptor(
            zone,
            runtime_NewClosure::kFunction,
            actual_argument_count as i32,
            runtime_NewClosure::kProperties,
            base_Flags_Flag_u32_e813d::new_Flag(if runtime_NewClosure::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            LazyDeoptOnThrow::new(false),
        );
        let can_throw: CanThrow = if op_and_Flags_Property_u8_ref_Property(
            runtime_NewClosure::kProperties,
            Operator::kNoThrow,
        )
        .to_u8()
            != 0
        {
            CanThrow::new(false)
        } else {
            CanThrow::new(true)
        };
        TSCallDescriptor::Create(
            descriptor,
            can_throw,
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl runtime_Descriptor_PropagateException {
    #[inline]
    pub unsafe fn Create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::GetRuntimeCallDescriptor(
            zone,
            runtime_PropagateException::kFunction,
            actual_argument_count as i32,
            runtime_PropagateException::kProperties,
            base_Flags_Flag_u32_e813d::new_Flag(
                if runtime_PropagateException::kCanTriggerLazyDeopt && caller_can_deopt {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            LazyDeoptOnThrow::new(false),
        );
        let can_throw: CanThrow =
            if op_and_Flags_Property_u8_ref_Property(runtime_PropagateException::kProperties, Operator::kNoThrow)
                .to_u8()
                != 0
            {
                CanThrow::new(false)
            } else {
                CanThrow::new(true)
            };
        TSCallDescriptor::Create(
            descriptor,
            can_throw,
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl runtime_Descriptor_StackGuard {
    #[inline]
    pub unsafe fn Create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::GetRuntimeCallDescriptor(
            zone,
            runtime_StackGuard::kFunction,
            actual_argument_count as i32,
            runtime_StackGuard::kProperties,
            base_Flags_Flag_u32_e813d::new_Flag(if runtime_StackGuard::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            LazyDeoptOnThrow::new(false),
        );
        let can_throw: CanThrow = if op_and_Flags_Property_u8_ref_Property(
            runtime_StackGuard::kProperties,
            Operator::kNoThrow,
        )
        .to_u8()
            != 0
        {
            CanThrow::new(false)
        } else {
            CanThrow::new(true)
        };
        TSCallDescriptor::Create(
            descriptor,
            can_throw,
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl runtime_Descriptor_StackGuardWithGap {
    #[inline]
    pub unsafe fn Create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::GetRuntimeCallDescriptor(
            zone,
            runtime_StackGuardWithGap::kFunction,
            actual_argument_count as i32,
            runtime_StackGuardWithGap::kProperties,
            base_Flags_Flag_u32_e813d::new_Flag(
                if runtime_StackGuardWithGap::kCanTriggerLazyDeopt && caller_can_deopt {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            LazyDeoptOnThrow::new(false),
        );
        let can_throw: CanThrow = if op_and_Flags_Property_u8_ref_Property(
            runtime_StackGuardWithGap::kProperties,
            Operator::kNoThrow,
        )
        .to_u8()
            != 0
        {
            CanThrow::new(false)
        } else {
            CanThrow::new(true)
        };
        TSCallDescriptor::Create(
            descriptor,
            can_throw,
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl runtime_Descriptor_StringCharCodeAt {
    #[inline]
    pub unsafe fn Create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::GetRuntimeCallDescriptor(
            zone,
            runtime_StringCharCodeAt::kFunction,
            actual_argument_count as i32,
            runtime_StringCharCodeAt::kProperties,
            base_Flags_Flag_u32_e813d::new_Flag(
                if runtime_StringCharCodeAt::kCanTriggerLazyDeopt && caller_can_deopt {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            LazyDeoptOnThrow::new(false),
        );
        let can_throw: CanThrow =
            if op_and_Flags_Property_u8_ref_Property(runtime_StringCharCodeAt::kProperties, Operator::kNoThrow).to_u8()
                != 0
            {
                CanThrow::new(false)
            } else {
                CanThrow::new(true)
            };
        TSCallDescriptor::Create(
            descriptor,
            can_throw,
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl runtime_Descriptor_StringToUpperCaseIntl {
    #[inline]
    pub unsafe fn Create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::GetRuntimeCallDescriptor(
            zone,
            runtime_StringToUpperCaseIntl::kFunction,
            actual_argument_count as i32,
            runtime_StringToUpperCaseIntl::kProperties,
            base_Flags_Flag_u32_e813d::new_Flag(
                if runtime_StringToUpperCaseIntl::kCanTriggerLazyDeopt && caller_can_deopt {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            LazyDeoptOnThrow::new(false),
        );
        let can_throw: CanThrow =
            if op_and_Flags_Property_u8_ref_Property(runtime_StringToUpperCaseIntl::kProperties, Operator::kNoThrow)
                .to_u8()
                != 0
            {
                CanThrow::new(false)
            } else {
                CanThrow::new(true)
            };
        TSCallDescriptor::Create(
            descriptor,
            can_throw,
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl runtime_Descriptor_SymbolDescriptiveString {
    #[inline]
    pub unsafe fn Create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::GetRuntimeCallDescriptor(
            zone,
            runtime_SymbolDescriptiveString::kFunction,
            actual_argument_count as i32,
            runtime_SymbolDescriptiveString::kProperties,
            base_Flags_Flag_u32_e813d::new_Flag(
                if runtime_SymbolDescriptiveString::kCanTriggerLazyDeopt && caller_can_deopt {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            LazyDeoptOnThrow::new(false),
        );
        let can_throw: CanThrow =
            if op_and_Flags_Property_u8_ref_Property(runtime_SymbolDescriptiveString::kProperties, Operator::kNoThrow)
                .to_u8()
                != 0
            {
                CanThrow::new(false)
            } else {
                CanThrow::new(true)
            };
        TSCallDescriptor::Create(
            descriptor,
            can_throw,
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl runtime_Descriptor_TerminateExecution {
    #[inline]
    pub unsafe fn Create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::GetRuntimeCallDescriptor(
            zone,
            runtime_TerminateExecution::kFunction,
            actual_argument_count as i32,
            runtime_TerminateExecution::kProperties,
            base_Flags_Flag_u32_e813d::new_Flag(
                if runtime_TerminateExecution::kCanTriggerLazyDeopt && caller_can_deopt {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            LazyDeoptOnThrow::new(false),
        );
        let can_throw: CanThrow =
            if op_and_Flags_Property_u8_ref_Property(runtime_TerminateExecution::kProperties, Operator::kNoThrow)
                .to_u8()
                != 0
            {
                CanThrow::new(false)
            } else {
                CanThrow::new(true)
            };
        TSCallDescriptor::Create(
            descriptor,
            can_throw,
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl runtime_Descriptor_dfa6 {
    #[inline]
    pub unsafe fn Create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::GetRuntimeCallDescriptor(
            zone,
            runtime_ThrowAccessedUninitializedVariable::kFunction,
            actual_argument_count as i32,
            runtime_ThrowAccessedUninitializedVariable::kProperties,
            base_Flags_Flag_u32_e813d::new_Flag(
                if runtime_ThrowAccessedUninitializedVariable::kCanTriggerLazyDeopt && caller_can_deopt {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            LazyDeoptOnThrow::new(false),
        );
        let can_throw: CanThrow = if op_and_Flags_Property_u8_ref_Property(
            runtime_ThrowAccessedUninitializedVariable::kProperties,
            Operator::kNoThrow,
        )
        .to_u8()
            != 0
        {
            CanThrow::new(false)
        } else {
            CanThrow::new(true)
        };
        TSCallDescriptor::Create(
            descriptor,
            can_throw,
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl runtime_Descriptor_ThrowCalledNonCallable {
    #[inline]
    pub unsafe fn Create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::GetRuntimeCallDescriptor(
            zone,
            runtime_ThrowCalledNonCallable::kFunction,
            actual_argument_count as i32,
            runtime_ThrowCalledNonCallable::kProperties,
            base_Flags_Flag_u32_e813d::new_Flag(
                if runtime_ThrowCalledNonCallable::kCanTriggerLazyDeopt && caller_can_deopt {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            LazyDeoptOnThrow::new(false),
        );
        let can_throw: CanThrow =
            if op_and_Flags_Property_u8_ref_Property(runtime_ThrowCalledNonCallable::kProperties, Operator::kNoThrow)
                .to_u8()
                != 0
            {
                CanThrow::new(false)
            } else {
                CanThrow::new(true)
            };
        TSCallDescriptor::Create(
            descriptor,
            can_throw,
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl runtime_Descriptor_f1cc {
    #[inline]
    pub unsafe fn Create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::GetRuntimeCallDescriptor(
            zone,
            runtime_ThrowConstructorReturnedNonObject::kFunction,
            actual_argument_count as i32,
            runtime_ThrowConstructorReturnedNonObject::kProperties,
            base_Flags_Flag_u32_e813d::new_Flag(
                if runtime_ThrowConstructorReturnedNonObject::kCanTriggerLazyDeopt && caller_can_deopt {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            LazyDeoptOnThrow::new(false),
        );
        let can_throw: CanThrow = if op_and_Flags_Property_u8_ref_Property(
            runtime_ThrowConstructorReturnedNonObject::kProperties,
            Operator::kNoThrow,
        )
        .to_u8()
            != 0
        {
            CanThrow::new(false)
        } else {
            CanThrow::new(true)
        };
        TSCallDescriptor::Create(
            descriptor,
            can_throw,
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl runtime_Descriptor_ThrowInvalidStringLength {
    #[inline]
    pub unsafe fn Create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::GetRuntimeCallDescriptor(
            zone,
            runtime_ThrowInvalidStringLength::kFunction,
            actual_argument_count as i32,
            runtime_ThrowInvalidStringLength::kProperties,
            base_Flags_Flag_u32_e813d::new_Flag(
                if runtime_ThrowInvalidStringLength::kCanTriggerLazyDeopt && caller_can_deopt {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            LazyDeoptOnThrow::new(false),
        );
        let can_throw: CanThrow =
            if op_and_Flags_Property_u8_ref_Property(runtime_ThrowInvalidStringLength::kProperties, Operator::kNoThrow)
                .to_u8()
                != 0
            {
                CanThrow::new(false)
            } else {
                CanThrow::new(true)
            };
        TSCallDescriptor::Create(
            descriptor,
            can_throw,
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl runtime_Descriptor_ThrowNotSuperConstructor {
    #[inline]
    pub unsafe fn Create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::GetRuntimeCallDescriptor(
            zone,
            runtime_ThrowNotSuperConstructor::kFunction,
            actual_argument_count as i32,
            runtime_ThrowNotSuperConstructor::kProperties,
            base_Flags_Flag_u32_e813d::new_Flag(
                if runtime_ThrowNotSuperConstructor::kCanTriggerLazyDeopt && caller_can_deopt {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            LazyDeoptOnThrow::new(false),
        );
        let can_throw: CanThrow =
            if op_and_Flags_Property_u8_ref_Property(runtime_ThrowNotSuperConstructor::kProperties, Operator::kNoThrow)
                .to_u8()
                != 0
            {
                CanThrow::new(false)
            } else {
                CanThrow::new(true)
            };
        TSCallDescriptor::Create(
            descriptor,
            can_throw,
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl runtime_Descriptor_ThrowSuperAlreadyCalledError {
    #[inline]
    pub unsafe fn Create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::GetRuntimeCallDescriptor(
            zone,
            runtime_ThrowSuperAlreadyCalledError::kFunction,
            actual_argument_count as i32,
            runtime_ThrowSuperAlreadyCalledError::kProperties,
            base_Flags_Flag_u32_e813d::new_Flag(
                if runtime_ThrowSuperAlreadyCalledError::kCanTriggerLazyDeopt && caller_can_deopt {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            LazyDeoptOnThrow::new(false),
        );
        let can_throw: CanThrow = if op_and_Flags_Property_u8_ref_Property(
            runtime_ThrowSuperAlreadyCalledError::kProperties,
            Operator::kNoThrow,
        )
        .to_u8()
            != 0
        {
            CanThrow::new(false)
        } else {
            CanThrow::new(true)
        };
        TSCallDescriptor::Create(
            descriptor,
            can_throw,
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl runtime_Descriptor_ThrowSuperNotCalled {
    #[inline]
    pub unsafe fn Create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::GetRuntimeCallDescriptor(
            zone,
            runtime_ThrowSuperNotCalled::kFunction,
            actual_argument_count as i32,
            runtime_ThrowSuperNotCalled::kProperties,
            base_Flags_Flag_u32_e813d::new_Flag(
                if runtime_ThrowSuperNotCalled::kCanTriggerLazyDeopt && caller_can_deopt {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            LazyDeoptOnThrow::new(false),
        );
        let can_throw: CanThrow =
            if op_and_Flags_Property_u8_ref_Property(runtime_ThrowSuperNotCalled::kProperties, Operator::kNoThrow)
                .to_u8()
                != 0
            {
                CanThrow::new(false)
            } else {
                CanThrow::new(true)
            };
        TSCallDescriptor::Create(
            descriptor,
            can_throw,
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl runtime_Descriptor_TransitionElementsKind {
    #[inline]
    pub unsafe fn Create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::GetRuntimeCallDescriptor(
            zone,
            runtime_TransitionElementsKind::kFunction,
            actual_argument_count as i32,
            runtime_TransitionElementsKind::kProperties,
            base_Flags_Flag_u32_e813d::new_Flag(
                if runtime_TransitionElementsKind::kCanTriggerLazyDeopt && caller_can_deopt {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            LazyDeoptOnThrow::new(false),
        );
        let can_throw: CanThrow =
            if op_and_Flags_Property_u8_ref_Property(runtime_TransitionElementsKind::kProperties, Operator::kNoThrow)
                .to_u8()
                != 0
            {
                CanThrow::new(false)
            } else {
                CanThrow::new(true)
            };
        TSCallDescriptor::Create(
            descriptor,
            can_throw,
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl runtime_Descriptor_TryMigrateInstance {
    #[inline]
    pub unsafe fn Create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::GetRuntimeCallDescriptor(
            zone,
            runtime_TryMigrateInstance::kFunction,
            actual_argument_count as i32,
            runtime_TryMigrateInstance::kProperties,
            base_Flags_Flag_u32_e813d::new_Flag(
                if runtime_TryMigrateInstance::kCanTriggerLazyDeopt && caller_can_deopt {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            LazyDeoptOnThrow::new(false),
        );
        let can_throw: CanThrow =
            if op_and_Flags_Property_u8_ref_Property(runtime_TryMigrateInstance::kProperties, Operator::kNoThrow)
                .to_u8()
                != 0
            {
                CanThrow::new(false)
            } else {
                CanThrow::new(true)
            };
        TSCallDescriptor::Create(
            descriptor,
            can_throw,
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl runtime_Descriptor_4a9c {
    #[inline]
    pub unsafe fn Create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::GetRuntimeCallDescriptor(
            zone,
            runtime_TryMigrateInstanceAndMarkMapAsMigrationTarget::kFunction,
            actual_argument_count as i32,
            runtime_TryMigrateInstanceAndMarkMapAsMigrationTarget::kProperties,
            base_Flags_Flag_u32_e813d::new_Flag(
                if runtime_TryMigrateInstanceAndMarkMapAsMigrationTarget::kCanTriggerLazyDeopt && caller_can_deopt {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            LazyDeoptOnThrow::new(false),
        );
        let can_throw: CanThrow = if op_and_Flags_Property_u8_ref_Property(
            runtime_TryMigrateInstanceAndMarkMapAsMigrationTarget::kProperties,
            Operator::kNoThrow,
        )
        .to_u8()
            != 0
        {
            CanThrow::new(false)
        } else {
            CanThrow::new(true)
        };
        TSCallDescriptor::Create(
            descriptor,
            can_throw,
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl runtime_Descriptor_WasmExternConvertAny {
    #[inline]
    pub unsafe fn Create(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::GetRuntimeCallDescriptor(
            zone,
            runtime_WasmExternConvertAny::kFunction,
            actual_argument_count as i32,
            runtime_WasmExternConvertAny::kProperties,
            base_Flags_Flag_u32_e813d::new_Flag(
                if runtime_WasmExternConvertAny::kCanTriggerLazyDeopt && caller_can_deopt {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            LazyDeoptOnThrow::new(false),
        );
        let can_throw: CanThrow =
            if op_and_Flags_Property_u8_ref_Property(runtime_WasmExternConvertAny::kProperties, Operator::kNoThrow)
                .to_u8()
                != 0
            {
                CanThrow::new(false)
            } else {
                CanThrow::new(true)
            };
        TSCallDescriptor::Create(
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
pub struct runtime_Abort {
    pub _empty: u8,
}

impl runtime_Abort {
    pub const kFunction: Runtime_FunctionId = Runtime::kAbort;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_Abort_Arguments {
    pub messageOrMessageId: V_Smi,
}

impl runtime_Abort_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut SmallVector_OpIndex_8,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_Smi(this, (*this).messageOrMessageId, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_Smi(
        this: *const Self,
        arg: V_Smi,
        args: *mut SmallVector_OpIndex_8,
        p3: bool,
        p4: IndexTag_0,
    ) {
        SmallVector_OpIndex_8::push_back(args, arg.base);
    }
}

impl runtime_Abort {
    pub const kCanTriggerLazyDeopt: bool = false;

    pub const kProperties: Flags_Property_u8 = Flags_Property_u8 { mask_: 96 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_BigIntUnaryOp {
    pub _empty: u8,
}

impl runtime_BigIntUnaryOp {
    pub const kFunction: Runtime_FunctionId = Runtime::kBigIntUnaryOp;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_BigIntUnaryOp_Arguments {
    pub x: V_BigInt,
    pub opcode: V_Smi,
}

impl runtime_BigIntUnaryOp_Arguments {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut SmallVector_OpIndex_8,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_BigInt(this, (*this).x, args, must_be_nullopt, tag);
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn CollectArguments_IndexTag_1(
        this: *const Self,
        args: *mut SmallVector_OpIndex_8,
        must_be_nullopt: bool,
        tag: IndexTag_1,
    ) {
        Self::CollectArgumentsImpl_V_Smi(this, (*this).opcode, args, must_be_nullopt, tag);
    }
}

impl runtime_BigIntUnaryOp {
    pub const kCanTriggerLazyDeopt: bool = false;

    pub const kProperties: Flags_Property_u8 = Flags_Property_u8 { mask_: 96 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_DateCurrentTime {
    pub _empty: u8,
}

impl runtime_DateCurrentTime {
    pub const kFunction: Runtime_FunctionId = Runtime::kDateCurrentTime;

    pub const kCanTriggerLazyDeopt: bool = false;

    pub const kProperties: Flags_Property_u8 = Flags_Property_u8 { mask_: 96 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_StackGuard {
    pub _empty: u8,
}

impl runtime_StackGuard {
    pub const kFunction: Runtime_FunctionId = Runtime::kStackGuard;

    pub const kCanTriggerLazyDeopt: bool = false;

    // TODO(nicohartmann@): Verify this.
    pub const kProperties: Flags_Property_u8 = Flags_Property_u8 { mask_: Operator::kNoProperties };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_StackGuardWithGap {
    pub _empty: u8,
}

impl runtime_StackGuardWithGap {
    pub const kFunction: Runtime_FunctionId = Runtime::kStackGuardWithGap;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_StackGuardWithGap_Arguments {
    pub gap: V_Smi,
}

impl runtime_StackGuardWithGap_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut SmallVector_OpIndex_8,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_Smi(this, (*this).gap, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_Smi(
        this: *const Self,
        arg: V_Smi,
        args: *mut SmallVector_OpIndex_8,
        p3: bool,
        p4: IndexTag_0,
    ) {
        SmallVector_OpIndex_8::push_back(args, arg.base);
    }
}

impl runtime_StackGuardWithGap {
    pub const kCanTriggerLazyDeopt: bool = true;

    // TODO(nicohartmann@): Verify this.
    pub const kProperties: Flags_Property_u8 = Flags_Property_u8 { mask_: Operator::kNoProperties };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_HandleNoHeapWritesInterrupts {
    pub _empty: u8,
}

impl runtime_HandleNoHeapWritesInterrupts {
    pub const kFunction: Runtime_FunctionId = Runtime::kHandleNoHeapWritesInterrupts;

    pub const kCanTriggerLazyDeopt: bool = true;

    pub const kProperties: Flags_Property_u8 = Flags_Property_u8 { mask_: Operator::kNoWrite };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_PropagateException {
    pub _empty: u8,
}

impl runtime_PropagateException {
    pub const kFunction: Runtime_FunctionId = Runtime::kPropagateException;

    pub const kCanTriggerLazyDeopt: bool = true;

    pub const kProperties: Flags_Property_u8 = Flags_Property_u8 { mask_: Operator::kNoProperties };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_ReThrow {
    pub _empty: u8,
}

impl runtime_ReThrow {
    pub const kFunction: Runtime_FunctionId = Runtime::kReThrow;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_ReThrow_Arguments {
    pub exception: V_Object,
}

impl runtime_ReThrow_Arguments {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut SmallVector_OpIndex_8,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_Object(this, (*this).exception, args, must_be_nullopt, tag);
    }
}

impl runtime_ReThrow {
    pub const kCanTriggerLazyDeopt: bool = false;

    pub const kProperties: Flags_Property_u8 = Flags_Property_u8 { mask_: Operator::kNoThrow };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_StringCharCodeAt {
    pub _empty: u8,
}

impl runtime_StringCharCodeAt {
    pub const kFunction: Runtime_FunctionId = Runtime::kStringCharCodeAt;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_StringCharCodeAt_Arguments {
    pub string: V_String_,
    pub index: V_Number,
}

impl runtime_StringCharCodeAt_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut SmallVector_OpIndex_8,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_String_(this, (*this).string, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_String_(
        this: *const Self,
        arg: V_String_,
        args: *mut SmallVector_OpIndex_8,
        p3: bool,
        p4: IndexTag_0,
    ) {
        SmallVector_OpIndex_8::push_back(args, arg.base);
        Self::CollectArguments_IndexTag_1(this, args, false, IndexTag_1 { _empty: 0 });
    }

    #[inline]
    pub unsafe fn CollectArguments_IndexTag_1(
        this: *const Self,
        args: *mut SmallVector_OpIndex_8,
        must_be_nullopt: bool,
        tag: IndexTag_1,
    ) {
        Self::CollectArgumentsImpl_V_Number(this, (*this).index, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_Number(
        this: *const Self,
        arg: V_Number,
        args: *mut SmallVector_OpIndex_8,
        p3: bool,
        p4: IndexTag_1,
    ) {
        SmallVector_OpIndex_8::push_back(args, arg.base);
    }
}

impl runtime_StringCharCodeAt {
    pub const kCanTriggerLazyDeopt: bool = false;

    pub const kProperties: Flags_Property_u8 = Flags_Property_u8 { mask_: 96 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_StringToUpperCaseIntl {
    pub _empty: u8,
}

impl runtime_StringToUpperCaseIntl {
    pub const kFunction: Runtime_FunctionId = Runtime::kStringToUpperCaseIntl;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_StringToUpperCaseIntl_Arguments {
    pub string: V_String_,
}

impl runtime_StringToUpperCaseIntl_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut SmallVector_OpIndex_8,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_String_(this, (*this).string, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_String_(
        this: *const Self,
        arg: V_String_,
        args: *mut SmallVector_OpIndex_8,
        p3: bool,
        p4: IndexTag_0,
    ) {
        SmallVector_OpIndex_8::push_back(args, arg.base);
    }
}

impl runtime_StringToUpperCaseIntl {
    pub const kCanTriggerLazyDeopt: bool = true;

    pub const kProperties: Flags_Property_u8 = Flags_Property_u8 { mask_: 28 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_SymbolDescriptiveString {
    pub _empty: u8,
}

impl runtime_SymbolDescriptiveString {
    pub const kFunction: Runtime_FunctionId = Runtime::kSymbolDescriptiveString;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_SymbolDescriptiveString_Arguments {
    pub symbol: V_Symbol,
}

impl runtime_SymbolDescriptiveString_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut SmallVector_OpIndex_8,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_Symbol(this, (*this).symbol, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_Symbol(
        this: *const Self,
        arg: V_Symbol,
        args: *mut SmallVector_OpIndex_8,
        p3: bool,
        p4: IndexTag_0,
    ) {
        SmallVector_OpIndex_8::push_back(args, arg.base);
    }
}

impl runtime_SymbolDescriptiveString {
    pub const kCanTriggerLazyDeopt: bool = true;

    pub const kProperties: Flags_Property_u8 = Flags_Property_u8 { mask_: Operator::kNoDeopt };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_TerminateExecution {
    pub _empty: u8,
}

impl runtime_TerminateExecution {
    pub const kFunction: Runtime_FunctionId = Runtime::kTerminateExecution;

    // Termination never resumes in JS, and Isolate::Throw does not walk frames
    // to construct a message for termination exceptions.
    pub const kCanTriggerLazyDeopt: bool = false;

    pub const kProperties: Flags_Property_u8 = Flags_Property_u8 { mask_: Operator::kNoDeopt };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_TransitionElementsKind {
    pub _empty: u8,
}

impl runtime_TransitionElementsKind {
    pub const kFunction: Runtime_FunctionId = Runtime::kTransitionElementsKind;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_TransitionElementsKind_Arguments {
    pub object: V_HeapObject,
    pub target_map: V_Map,
}

impl runtime_TransitionElementsKind_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut SmallVector_OpIndex_8,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_HeapObject(this, (*this).object, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_HeapObject(
        this: *const Self,
        arg: V_HeapObject,
        args: *mut SmallVector_OpIndex_8,
        p3: bool,
        p4: IndexTag_0,
    ) {
        SmallVector_OpIndex_8::push_back(args, arg.base);
        Self::CollectArguments_IndexTag_1(this, args, false, IndexTag_1 { _empty: 0 });
    }

    #[inline]
    pub unsafe fn CollectArguments_IndexTag_1(
        this: *const Self,
        args: *mut SmallVector_OpIndex_8,
        must_be_nullopt: bool,
        tag: IndexTag_1,
    ) {
        Self::CollectArgumentsImpl_V_Map(this, (*this).target_map, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_Map(
        this: *const Self,
        arg: V_Map,
        args: *mut SmallVector_OpIndex_8,
        p3: bool,
        p4: IndexTag_1,
    ) {
        SmallVector_OpIndex_8::push_back(args, arg.base);
    }
}

impl runtime_TransitionElementsKind {
    pub const kCanTriggerLazyDeopt: bool = false;

    pub const kProperties: Flags_Property_u8 = Flags_Property_u8 { mask_: 96 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_TryMigrateInstance {
    pub _empty: u8,
}

impl runtime_TryMigrateInstance {
    pub const kFunction: Runtime_FunctionId = Runtime::kTryMigrateInstance;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_TryMigrateInstance_Arguments {
    pub heap_object: V_HeapObject,
}

impl runtime_TryMigrateInstance_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut SmallVector_OpIndex_8,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_HeapObject(this, (*this).heap_object, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_HeapObject(
        this: *const Self,
        arg: V_HeapObject,
        args: *mut SmallVector_OpIndex_8,
        p3: bool,
        p4: IndexTag_0,
    ) {
        SmallVector_OpIndex_8::push_back(args, arg.base);
    }
}

impl runtime_TryMigrateInstance {
    pub const kCanTriggerLazyDeopt: bool = false;

    pub const kProperties: Flags_Property_u8 = Flags_Property_u8 { mask_: 96 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_TryMigrateInstanceAndMarkMapAsMigrationTarget {
    pub _empty: u8,
}

impl runtime_TryMigrateInstanceAndMarkMapAsMigrationTarget {
    pub const kFunction: Runtime_FunctionId = Runtime::kTryMigrateInstanceAndMarkMapAsMigrationTarget;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_TryMigrateInstanceAndMarkMapAsMigrationTarget_Arguments {
    pub heap_object: V_HeapObject,
}

impl runtime_TryMigrateInstanceAndMarkMapAsMigrationTarget_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut SmallVector_OpIndex_8,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_HeapObject(this, (*this).heap_object, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_HeapObject(
        this: *const Self,
        arg: V_HeapObject,
        args: *mut SmallVector_OpIndex_8,
        p3: bool,
        p4: IndexTag_0,
    ) {
        SmallVector_OpIndex_8::push_back(args, arg.base);
    }
}

impl runtime_TryMigrateInstanceAndMarkMapAsMigrationTarget {
    pub const kCanTriggerLazyDeopt: bool = false;

    pub const kProperties: Flags_Property_u8 = Flags_Property_u8 { mask_: 96 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_ThrowAccessedUninitializedVariable {
    pub _empty: u8,
}

impl runtime_ThrowAccessedUninitializedVariable {
    pub const kFunction: Runtime_FunctionId = Runtime::kThrowAccessedUninitializedVariable;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_ThrowAccessedUninitializedVariable_Arguments {
    pub object: V_Object,
}

impl runtime_ThrowAccessedUninitializedVariable_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut SmallVector_OpIndex_8,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_Object(this, (*this).object, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_Object(
        this: *const Self,
        arg: V_Object,
        args: *mut SmallVector_OpIndex_8,
        p3: bool,
        p4: IndexTag_0,
    ) {
        SmallVector_OpIndex_8::push_back(args, arg.base);
    }
}

impl runtime_ThrowAccessedUninitializedVariable {
    pub const kCanTriggerLazyDeopt: bool = true;

    pub const kProperties: Flags_Property_u8 = Flags_Property_u8 { mask_: Operator::kNoProperties };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_ThrowConstructorReturnedNonObject {
    pub _empty: u8,
}

impl runtime_ThrowConstructorReturnedNonObject {
    pub const kFunction: Runtime_FunctionId = Runtime::kThrowConstructorReturnedNonObject;

    pub const kCanTriggerLazyDeopt: bool = true;

    pub const kProperties: Flags_Property_u8 = Flags_Property_u8 { mask_: Operator::kNoProperties };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_ThrowNotSuperConstructor {
    pub _empty: u8,
}

impl runtime_ThrowNotSuperConstructor {
    pub const kFunction: Runtime_FunctionId = Runtime::kThrowNotSuperConstructor;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_ThrowNotSuperConstructor_Arguments {
    pub constructor: V_Object,
    pub function: V_Object,
}

impl runtime_ThrowNotSuperConstructor_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut SmallVector_OpIndex_8,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_Object(this, (*this).constructor, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_Object(
        this: *const Self,
        arg: V_Object,
        args: *mut SmallVector_OpIndex_8,
        p3: bool,
        p4: IndexTag_0,
    ) {
        SmallVector_OpIndex_8::push_back(args, arg.base);
        Self::CollectArguments_IndexTag_1(this, args, false, IndexTag_1 { _empty: 0 });
    }

    #[inline]
    pub unsafe fn CollectArguments_IndexTag_1(
        this: *const Self,
        args: *mut SmallVector_OpIndex_8,
        must_be_nullopt: bool,
        tag: IndexTag_1,
    ) {
        Self::CollectArgumentsImpl_V_Object_IndexTag_1(this, (*this).function, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_Object_IndexTag_1(
        this: *const Self,
        arg: V_Object,
        args: *mut SmallVector_OpIndex_8,
        p3: bool,
        p4: IndexTag_1,
    ) {
        SmallVector_OpIndex_8::push_back(args, arg.base);
    }
}

impl runtime_ThrowNotSuperConstructor {
    pub const kCanTriggerLazyDeopt: bool = true;

    pub const kProperties: Flags_Property_u8 = Flags_Property_u8 { mask_: Operator::kNoProperties };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_ThrowSuperAlreadyCalledError {
    pub _empty: u8,
}

impl runtime_ThrowSuperAlreadyCalledError {
    pub const kFunction: Runtime_FunctionId = Runtime::kThrowSuperAlreadyCalledError;

    pub const kCanTriggerLazyDeopt: bool = true;

    pub const kProperties: Flags_Property_u8 = Flags_Property_u8 { mask_: Operator::kNoProperties };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_ThrowSuperNotCalled {
    pub _empty: u8,
}

impl runtime_ThrowSuperNotCalled {
    pub const kFunction: Runtime_FunctionId = Runtime::kThrowSuperNotCalled;

    pub const kCanTriggerLazyDeopt: bool = true;

    pub const kProperties: Flags_Property_u8 = Flags_Property_u8 { mask_: Operator::kNoProperties };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_ThrowCalledNonCallable {
    pub _empty: u8,
}

impl runtime_ThrowCalledNonCallable {
    pub const kFunction: Runtime_FunctionId = Runtime::kThrowCalledNonCallable;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_ThrowCalledNonCallable_Arguments {
    pub value: V_Object,
}

impl runtime_ThrowCalledNonCallable_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut SmallVector_OpIndex_8,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_Object(this, (*this).value, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_Object(
        this: *const Self,
        arg: V_Object,
        args: *mut SmallVector_OpIndex_8,
        p3: bool,
        p4: IndexTag_0,
    ) {
        SmallVector_OpIndex_8::push_back(args, arg.base);
    }
}

impl runtime_ThrowCalledNonCallable {
    pub const kCanTriggerLazyDeopt: bool = true;

    pub const kProperties: Flags_Property_u8 = Flags_Property_u8 { mask_: Operator::kNoProperties };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_ThrowInvalidStringLength {
    pub _empty: u8,
}

impl runtime_ThrowInvalidStringLength {
    pub const kFunction: Runtime_FunctionId = Runtime::kThrowInvalidStringLength;

    pub const kCanTriggerLazyDeopt: bool = true;

    pub const kProperties: Flags_Property_u8 = Flags_Property_u8 { mask_: Operator::kNoProperties };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_ThrowTypeError {
    pub _empty: u8,
}

impl runtime_ThrowTypeError {
    pub const kFunction: Runtime_FunctionId = Runtime::kThrowTypeError;
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_ThrowTypeError_Arguments {
    pub template_index: V_Smi,
    pub arg0: OptionalV_Object,
    pub arg1: OptionalV_Object,
    pub arg2: OptionalV_Object,
}

#[cfg(feature = "unittests")]
impl runtime_ThrowTypeError_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut SmallVector_OpIndex_8,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_Smi(this, (*this).template_index, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArguments_IndexTag_1(
        this: *const Self,
        args: *mut SmallVector_OpIndex_8,
        must_be_nullopt: bool,
        tag: IndexTag_1,
    ) {
        Self::CollectArgumentsImpl_OptionalV_Object(this, (*this).arg0, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArguments_IndexTag_2(
        this: *const Self,
        args: *mut SmallVector_OpIndex_8,
        must_be_nullopt: bool,
        tag: IndexTag_2,
    ) {
        Self::CollectArgumentsImpl_OptionalV_Object_IndexTag_2(this, (*this).arg1, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArguments_IndexTag_3(
        this: *const Self,
        args: *mut SmallVector_OpIndex_8,
        must_be_nullopt: bool,
        tag: IndexTag_3,
    ) {
        Self::CollectArgumentsImpl_OptionalV_Object_IndexTag_3(this, (*this).arg2, args, must_be_nullopt, tag);
    }
}

impl runtime_ThrowTypeError {
    pub const kCanTriggerLazyDeopt: bool = false;

    pub const kProperties: Flags_Property_u8 = Flags_Property_u8 { mask_: Operator::kNoProperties };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_NewClosure {
    pub _empty: u8,
}

impl runtime_NewClosure {
    pub const kFunction: Runtime_FunctionId = Runtime::kNewClosure;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_NewClosure_Arguments {
    pub shared_function_info: V_SharedFunctionInfo,
    pub feedback_cell: V_FeedbackCell,
}

impl runtime_NewClosure_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut SmallVector_OpIndex_8,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_SharedFunctionInfo(this, (*this).shared_function_info, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_SharedFunctionInfo(
        this: *const Self,
        arg: V_SharedFunctionInfo,
        args: *mut SmallVector_OpIndex_8,
        p3: bool,
        p4: IndexTag_0,
    ) {
        SmallVector_OpIndex_8::push_back(args, arg.base);
        Self::CollectArguments_IndexTag_1(this, args, false, IndexTag_1 { _empty: 0 });
    }

    #[inline]
    pub unsafe fn CollectArguments_IndexTag_1(
        this: *const Self,
        args: *mut SmallVector_OpIndex_8,
        must_be_nullopt: bool,
        tag: IndexTag_1,
    ) {
        Self::CollectArgumentsImpl_V_FeedbackCell(this, (*this).feedback_cell, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_FeedbackCell(
        this: *const Self,
        arg: V_FeedbackCell,
        args: *mut SmallVector_OpIndex_8,
        p3: bool,
        p4: IndexTag_1,
    ) {
        SmallVector_OpIndex_8::push_back(args, arg.base);
    }
}

impl runtime_NewClosure {
    pub const kCanTriggerLazyDeopt: bool = false;

    pub const kProperties: Flags_Property_u8 = Flags_Property_u8 { mask_: Operator::kNoThrow };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_HasInPrototypeChain {
    pub _empty: u8,
}

impl runtime_HasInPrototypeChain {
    pub const kFunction: Runtime_FunctionId = Runtime::kHasInPrototypeChain;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_HasInPrototypeChain_Arguments {
    pub object: V_Object,
    pub prototype: V_Object,
}

impl runtime_HasInPrototypeChain_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut SmallVector_OpIndex_8,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_Object(this, (*this).object, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_Object(
        this: *const Self,
        arg: V_Object,
        args: *mut SmallVector_OpIndex_8,
        p3: bool,
        p4: IndexTag_0,
    ) {
        SmallVector_OpIndex_8::push_back(args, arg.base);
        Self::CollectArguments_IndexTag_1(this, args, false, IndexTag_1 { _empty: 0 });
    }

    #[inline]
    pub unsafe fn CollectArguments_IndexTag_1(
        this: *const Self,
        args: *mut SmallVector_OpIndex_8,
        must_be_nullopt: bool,
        tag: IndexTag_1,
    ) {
        Self::CollectArgumentsImpl_V_Object_IndexTag_1(this, (*this).prototype, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_Object_IndexTag_1(
        this: *const Self,
        arg: V_Object,
        args: *mut SmallVector_OpIndex_8,
        p3: bool,
        p4: IndexTag_1,
    ) {
        SmallVector_OpIndex_8::push_back(args, arg.base);
    }
}

impl runtime_HasInPrototypeChain {
    pub const kCanTriggerLazyDeopt: bool = true;

    pub const kProperties: Flags_Property_u8 = Flags_Property_u8 { mask_: Operator::kNoProperties };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_MajorGCForCompilerTesting {
    pub _empty: u8,
}

impl runtime_MajorGCForCompilerTesting {
    pub const kFunction: Runtime_FunctionId = Runtime::kMajorGCForCompilerTesting;

    // A GC never triggers a lazy deoptimization for the topmost optimized
    // frame.
    pub const kCanTriggerLazyDeopt: bool = false;

    pub const kProperties: Flags_Property_u8 = Flags_Property_u8 { mask_: Operator::kFoldable };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 16 },
        consumes: EffectDimensions { bits: 32 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_ArrayIsArray {
    pub _empty: u8,
}

impl runtime_ArrayIsArray {
    pub const kFunction: Runtime_FunctionId = Runtime::kArrayIsArray;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_ArrayIsArray_Arguments {
    pub input: V_Object,
}

impl runtime_ArrayIsArray_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut SmallVector_OpIndex_8,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_Object(this, (*this).input, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_Object(
        this: *const Self,
        arg: V_Object,
        args: *mut SmallVector_OpIndex_8,
        p3: bool,
        p4: IndexTag_0,
    ) {
        SmallVector_OpIndex_8::push_back(args, arg.base);
    }
}

impl runtime_ArrayIsArray {
    // TODO(dmercadier): check if this can really lazy deopt.
    pub const kCanTriggerLazyDeopt: bool = true;

    pub const kProperties: Flags_Property_u8 = Flags_Property_u8 { mask_: Operator::kNoProperties };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_WasmExternConvertAny {
    pub _empty: u8,
}

impl runtime_WasmExternConvertAny {
    pub const kFunction: Runtime_FunctionId = Runtime::kWasmExternConvertAny;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_WasmExternConvertAny_Arguments {
    pub object: V_Object,
}

impl runtime_WasmExternConvertAny_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut SmallVector_OpIndex_8,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_Object(this, (*this).object, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_Object(
        this: *const Self,
        arg: V_Object,
        args: *mut SmallVector_OpIndex_8,
        p3: bool,
        p4: IndexTag_0,
    ) {
        SmallVector_OpIndex_8::push_back(args, arg.base);
    }
}

impl runtime_WasmExternConvertAny {
    pub const kCanTriggerLazyDeopt: bool = false;

    pub const kProperties: Flags_Property_u8 = Flags_Property_u8 { mask_: Operator::kEliminatable };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 21 },
        consumes: EffectDimensions { bits: 101 },
        bits: 7,
        unused_padding_2: 0,
    };
}
