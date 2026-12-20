// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/runtime-call-descriptors.h

use crate::opaque::{CanThrowTag, LazyDeoptOnThrowTag};
use crate::src::base::flags::{Flags, base_op_and_T_T_da37f};
use crate::src::base::small_vector::base_SmallVector_fb147;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::compiler::js_operator::JSWasmCallParameters;
use crate::src::compiler::linkage::{CallDescriptor, Linkage};
use crate::src::compiler::operator::Operator;
use crate::src::compiler::turboshaft::call_descriptors_util::{IndexTag, IndexTag_0};
use crate::src::compiler::turboshaft::index::{OpIndex, OptionalV, V, V_Number};
use crate::src::compiler::turboshaft::operations::{EffectDimensions, OpEffects, TSCallDescriptor};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map::Map;
use crate::src::objects::name::Symbol;
use crate::src::objects::objects::Object;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::runtime::runtime::{Runtime, Runtime_FunctionId};
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_Descriptor<Derived> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Derived>,
}

/// Default effects are CanCallAnything to be as safe as possible. Individual
/// RuntimeCallDescriptor can declare their own kEffects fields with narrower
/// effects if desired.
pub const kEffects: OpEffects = OpEffects {
    produces: EffectDimensions { bits: 95 },
    consumes: EffectDimensions { bits: 111 },
    bits: 7,
    unused_padding_2: 0,
};

impl runtime_Descriptor<runtime_Abort> {
    #[inline]
    pub unsafe fn turboshaft_Create_usize_Zone_ptr_LazyDeoptOnThrow_bool_9c3d7(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::GetRuntimeCallDescriptor(
            zone,
            runtime_Abort::kFunction,
            actual_argument_count as i32,
            runtime_Abort::kProperties,
            <Flags<u32>>::base_new_T_a7beb(if runtime_Abort::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if base_op_and_T_T_da37f(runtime_Abort::kProperties, Operator::kNoThrow).base_to_u8_const_a53a3() != 0 {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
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

impl runtime_Descriptor<runtime_ArrayIsArray> {
    #[inline]
    pub unsafe fn turboshaft_Create_usize_Zone_ptr_LazyDeoptOnThrow_bool_fb32b(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::GetRuntimeCallDescriptor(
            zone,
            runtime_ArrayIsArray::kFunction,
            actual_argument_count as i32,
            runtime_ArrayIsArray::kProperties,
            <Flags<u32>>::base_new_T_a7beb(if runtime_ArrayIsArray::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if base_op_and_T_T_da37f(runtime_ArrayIsArray::kProperties, Operator::kNoThrow).base_to_u8_const_a53a3()
                != 0
            {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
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

impl runtime_Descriptor<runtime_DateCurrentTime> {
    #[inline]
    pub unsafe fn turboshaft_Create_usize_Zone_ptr_LazyDeoptOnThrow_bool_a72ef(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::GetRuntimeCallDescriptor(
            zone,
            runtime_DateCurrentTime::kFunction,
            actual_argument_count as i32,
            runtime_DateCurrentTime::kProperties,
            <Flags<u32>>::base_new_T_a7beb(if runtime_DateCurrentTime::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if base_op_and_T_T_da37f(runtime_DateCurrentTime::kProperties, Operator::kNoThrow).base_to_u8_const_a53a3()
                != 0
            {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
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

impl runtime_Descriptor<runtime_HandleNoHeapWritesInterrupts> {
    #[inline]
    pub unsafe fn turboshaft_Create_usize_Zone_ptr_LazyDeoptOnThrow_bool_52c1d(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::GetRuntimeCallDescriptor(
            zone,
            runtime_HandleNoHeapWritesInterrupts::kFunction,
            actual_argument_count as i32,
            runtime_HandleNoHeapWritesInterrupts::kProperties,
            <Flags<u32>>::base_new_T_a7beb(
                if runtime_HandleNoHeapWritesInterrupts::kCanTriggerLazyDeopt && caller_can_deopt {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if base_op_and_T_T_da37f(runtime_HandleNoHeapWritesInterrupts::kProperties, Operator::kNoThrow)
                .base_to_u8_const_a53a3()
                != 0
            {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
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

impl runtime_Descriptor<runtime_HasInPrototypeChain> {
    #[inline]
    pub unsafe fn turboshaft_Create_usize_Zone_ptr_LazyDeoptOnThrow_bool_4797b(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::GetRuntimeCallDescriptor(
            zone,
            runtime_HasInPrototypeChain::kFunction,
            actual_argument_count as i32,
            runtime_HasInPrototypeChain::kProperties,
            <Flags<u32>>::base_new_T_a7beb(if runtime_HasInPrototypeChain::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if base_op_and_T_T_da37f(runtime_HasInPrototypeChain::kProperties, Operator::kNoThrow)
                .base_to_u8_const_a53a3()
                != 0
            {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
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

impl runtime_Descriptor<runtime_MajorGCForCompilerTesting> {
    #[inline]
    pub unsafe fn turboshaft_Create_usize_Zone_ptr_LazyDeoptOnThrow_bool_4bac7(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::GetRuntimeCallDescriptor(
            zone,
            runtime_MajorGCForCompilerTesting::kFunction,
            actual_argument_count as i32,
            runtime_MajorGCForCompilerTesting::kProperties,
            <Flags<u32>>::base_new_T_a7beb(
                if runtime_MajorGCForCompilerTesting::kCanTriggerLazyDeopt && caller_can_deopt {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if base_op_and_T_T_da37f(runtime_MajorGCForCompilerTesting::kProperties, Operator::kNoThrow)
                .base_to_u8_const_a53a3()
                != 0
            {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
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

impl runtime_Descriptor<runtime_NewClosure> {
    #[inline]
    pub unsafe fn turboshaft_Create_usize_Zone_ptr_LazyDeoptOnThrow_bool_9a9e1(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::GetRuntimeCallDescriptor(
            zone,
            runtime_NewClosure::kFunction,
            actual_argument_count as i32,
            runtime_NewClosure::kProperties,
            <Flags<u32>>::base_new_T_a7beb(if runtime_NewClosure::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if base_op_and_T_T_da37f(runtime_NewClosure::kProperties, Operator::kNoThrow).base_to_u8_const_a53a3() != 0
            {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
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

impl runtime_Descriptor<runtime_PropagateException> {
    #[inline]
    pub unsafe fn turboshaft_Create_usize_Zone_ptr_LazyDeoptOnThrow_bool_84e75(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::GetRuntimeCallDescriptor(
            zone,
            runtime_PropagateException::kFunction,
            actual_argument_count as i32,
            runtime_PropagateException::kProperties,
            <Flags<u32>>::base_new_T_a7beb(if runtime_PropagateException::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if base_op_and_T_T_da37f(runtime_PropagateException::kProperties, Operator::kNoThrow)
                .base_to_u8_const_a53a3()
                != 0
            {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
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

impl runtime_Descriptor<runtime_StackGuard> {
    #[inline]
    pub unsafe fn turboshaft_Create_usize_Zone_ptr_LazyDeoptOnThrow_bool_78f2a(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::GetRuntimeCallDescriptor(
            zone,
            runtime_StackGuard::kFunction,
            actual_argument_count as i32,
            runtime_StackGuard::kProperties,
            <Flags<u32>>::base_new_T_a7beb(if runtime_StackGuard::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if base_op_and_T_T_da37f(runtime_StackGuard::kProperties, Operator::kNoThrow).base_to_u8_const_a53a3() != 0
            {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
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

impl runtime_Descriptor<runtime_StackGuardWithGap> {
    #[inline]
    pub unsafe fn turboshaft_Create_usize_Zone_ptr_LazyDeoptOnThrow_bool_2f19c(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::GetRuntimeCallDescriptor(
            zone,
            runtime_StackGuardWithGap::kFunction,
            actual_argument_count as i32,
            runtime_StackGuardWithGap::kProperties,
            <Flags<u32>>::base_new_T_a7beb(if runtime_StackGuardWithGap::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if base_op_and_T_T_da37f(runtime_StackGuardWithGap::kProperties, Operator::kNoThrow)
                .base_to_u8_const_a53a3()
                != 0
            {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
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

impl runtime_Descriptor<runtime_StringCharCodeAt> {
    #[inline]
    pub unsafe fn turboshaft_Create_usize_Zone_ptr_LazyDeoptOnThrow_bool_81e6c(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::GetRuntimeCallDescriptor(
            zone,
            runtime_StringCharCodeAt::kFunction,
            actual_argument_count as i32,
            runtime_StringCharCodeAt::kProperties,
            <Flags<u32>>::base_new_T_a7beb(if runtime_StringCharCodeAt::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
        );
        let can_throw: StrongAlias<CanThrowTag, bool> = if base_op_and_T_T_da37f(
            runtime_StringCharCodeAt::kProperties,
            Operator::kNoThrow,
        )
        .base_to_u8_const_a53a3()
            != 0
        {
            StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
        } else {
            StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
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

impl runtime_Descriptor<runtime_StringToUpperCaseIntl> {
    #[inline]
    pub unsafe fn turboshaft_Create_usize_Zone_ptr_LazyDeoptOnThrow_bool_022da(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::GetRuntimeCallDescriptor(
            zone,
            runtime_StringToUpperCaseIntl::kFunction,
            actual_argument_count as i32,
            runtime_StringToUpperCaseIntl::kProperties,
            <Flags<u32>>::base_new_T_a7beb(
                if runtime_StringToUpperCaseIntl::kCanTriggerLazyDeopt && caller_can_deopt {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if base_op_and_T_T_da37f(runtime_StringToUpperCaseIntl::kProperties, Operator::kNoThrow)
                .base_to_u8_const_a53a3()
                != 0
            {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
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

impl runtime_Descriptor<runtime_SymbolDescriptiveString> {
    #[inline]
    pub unsafe fn turboshaft_Create_usize_Zone_ptr_LazyDeoptOnThrow_bool_9fae4(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::GetRuntimeCallDescriptor(
            zone,
            runtime_SymbolDescriptiveString::kFunction,
            actual_argument_count as i32,
            runtime_SymbolDescriptiveString::kProperties,
            <Flags<u32>>::base_new_T_a7beb(
                if runtime_SymbolDescriptiveString::kCanTriggerLazyDeopt && caller_can_deopt {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if base_op_and_T_T_da37f(runtime_SymbolDescriptiveString::kProperties, Operator::kNoThrow)
                .base_to_u8_const_a53a3()
                != 0
            {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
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

impl runtime_Descriptor<runtime_TerminateExecution> {
    #[inline]
    pub unsafe fn turboshaft_Create_usize_Zone_ptr_LazyDeoptOnThrow_bool_b69cc(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::GetRuntimeCallDescriptor(
            zone,
            runtime_TerminateExecution::kFunction,
            actual_argument_count as i32,
            runtime_TerminateExecution::kProperties,
            <Flags<u32>>::base_new_T_a7beb(if runtime_TerminateExecution::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if base_op_and_T_T_da37f(runtime_TerminateExecution::kProperties, Operator::kNoThrow)
                .base_to_u8_const_a53a3()
                != 0
            {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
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

impl runtime_Descriptor<runtime_ThrowAccessedUninitializedVariable> {
    #[inline]
    pub unsafe fn turboshaft_Create_usize_Zone_ptr_LazyDeoptOnThrow_bool_ac219(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::GetRuntimeCallDescriptor(
            zone,
            runtime_ThrowAccessedUninitializedVariable::kFunction,
            actual_argument_count as i32,
            runtime_ThrowAccessedUninitializedVariable::kProperties,
            <Flags<u32>>::base_new_T_a7beb(
                if runtime_ThrowAccessedUninitializedVariable::kCanTriggerLazyDeopt && caller_can_deopt {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if base_op_and_T_T_da37f(runtime_ThrowAccessedUninitializedVariable::kProperties, Operator::kNoThrow)
                .base_to_u8_const_a53a3()
                != 0
            {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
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

impl runtime_Descriptor<runtime_ThrowCalledNonCallable> {
    #[inline]
    pub unsafe fn turboshaft_Create_usize_Zone_ptr_LazyDeoptOnThrow_bool_998ed(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::GetRuntimeCallDescriptor(
            zone,
            runtime_ThrowCalledNonCallable::kFunction,
            actual_argument_count as i32,
            runtime_ThrowCalledNonCallable::kProperties,
            <Flags<u32>>::base_new_T_a7beb(
                if runtime_ThrowCalledNonCallable::kCanTriggerLazyDeopt && caller_can_deopt {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if base_op_and_T_T_da37f(runtime_ThrowCalledNonCallable::kProperties, Operator::kNoThrow)
                .base_to_u8_const_a53a3()
                != 0
            {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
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

impl runtime_Descriptor<runtime_ThrowConstructorReturnedNonObject> {
    #[inline]
    pub unsafe fn turboshaft_Create_usize_Zone_ptr_LazyDeoptOnThrow_bool_f33b2(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::GetRuntimeCallDescriptor(
            zone,
            runtime_ThrowConstructorReturnedNonObject::kFunction,
            actual_argument_count as i32,
            runtime_ThrowConstructorReturnedNonObject::kProperties,
            <Flags<u32>>::base_new_T_a7beb(
                if runtime_ThrowConstructorReturnedNonObject::kCanTriggerLazyDeopt && caller_can_deopt {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if base_op_and_T_T_da37f(runtime_ThrowConstructorReturnedNonObject::kProperties, Operator::kNoThrow)
                .base_to_u8_const_a53a3()
                != 0
            {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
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

impl runtime_Descriptor<runtime_ThrowInvalidStringLength> {
    #[inline]
    pub unsafe fn turboshaft_Create_usize_Zone_ptr_LazyDeoptOnThrow_bool_34b7c(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::GetRuntimeCallDescriptor(
            zone,
            runtime_ThrowInvalidStringLength::kFunction,
            actual_argument_count as i32,
            runtime_ThrowInvalidStringLength::kProperties,
            <Flags<u32>>::base_new_T_a7beb(
                if runtime_ThrowInvalidStringLength::kCanTriggerLazyDeopt && caller_can_deopt {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if base_op_and_T_T_da37f(runtime_ThrowInvalidStringLength::kProperties, Operator::kNoThrow)
                .base_to_u8_const_a53a3()
                != 0
            {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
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

impl runtime_Descriptor<runtime_ThrowNotSuperConstructor> {
    #[inline]
    pub unsafe fn turboshaft_Create_usize_Zone_ptr_LazyDeoptOnThrow_bool_79f51(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::GetRuntimeCallDescriptor(
            zone,
            runtime_ThrowNotSuperConstructor::kFunction,
            actual_argument_count as i32,
            runtime_ThrowNotSuperConstructor::kProperties,
            <Flags<u32>>::base_new_T_a7beb(
                if runtime_ThrowNotSuperConstructor::kCanTriggerLazyDeopt && caller_can_deopt {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if base_op_and_T_T_da37f(runtime_ThrowNotSuperConstructor::kProperties, Operator::kNoThrow)
                .base_to_u8_const_a53a3()
                != 0
            {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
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

impl runtime_Descriptor<runtime_ThrowSuperAlreadyCalledError> {
    #[inline]
    pub unsafe fn turboshaft_Create_usize_Zone_ptr_LazyDeoptOnThrow_bool_95ae6(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::GetRuntimeCallDescriptor(
            zone,
            runtime_ThrowSuperAlreadyCalledError::kFunction,
            actual_argument_count as i32,
            runtime_ThrowSuperAlreadyCalledError::kProperties,
            <Flags<u32>>::base_new_T_a7beb(
                if runtime_ThrowSuperAlreadyCalledError::kCanTriggerLazyDeopt && caller_can_deopt {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if base_op_and_T_T_da37f(runtime_ThrowSuperAlreadyCalledError::kProperties, Operator::kNoThrow)
                .base_to_u8_const_a53a3()
                != 0
            {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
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

impl runtime_Descriptor<runtime_ThrowSuperNotCalled> {
    #[inline]
    pub unsafe fn turboshaft_Create_usize_Zone_ptr_LazyDeoptOnThrow_bool_32b4d(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::GetRuntimeCallDescriptor(
            zone,
            runtime_ThrowSuperNotCalled::kFunction,
            actual_argument_count as i32,
            runtime_ThrowSuperNotCalled::kProperties,
            <Flags<u32>>::base_new_T_a7beb(if runtime_ThrowSuperNotCalled::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if base_op_and_T_T_da37f(runtime_ThrowSuperNotCalled::kProperties, Operator::kNoThrow)
                .base_to_u8_const_a53a3()
                != 0
            {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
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

impl runtime_Descriptor<runtime_TransitionElementsKind> {
    #[inline]
    pub unsafe fn turboshaft_Create_usize_Zone_ptr_LazyDeoptOnThrow_bool_5cbd1(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::GetRuntimeCallDescriptor(
            zone,
            runtime_TransitionElementsKind::kFunction,
            actual_argument_count as i32,
            runtime_TransitionElementsKind::kProperties,
            <Flags<u32>>::base_new_T_a7beb(
                if runtime_TransitionElementsKind::kCanTriggerLazyDeopt && caller_can_deopt {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if base_op_and_T_T_da37f(runtime_TransitionElementsKind::kProperties, Operator::kNoThrow)
                .base_to_u8_const_a53a3()
                != 0
            {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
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

impl runtime_Descriptor<runtime_TryMigrateInstance> {
    #[inline]
    pub unsafe fn turboshaft_Create_usize_Zone_ptr_LazyDeoptOnThrow_bool_7bda0(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::GetRuntimeCallDescriptor(
            zone,
            runtime_TryMigrateInstance::kFunction,
            actual_argument_count as i32,
            runtime_TryMigrateInstance::kProperties,
            <Flags<u32>>::base_new_T_a7beb(if runtime_TryMigrateInstance::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if base_op_and_T_T_da37f(runtime_TryMigrateInstance::kProperties, Operator::kNoThrow)
                .base_to_u8_const_a53a3()
                != 0
            {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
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

impl runtime_Descriptor<runtime_TryMigrateInstanceAndMarkMapAsMigrationTarget> {
    #[inline]
    pub unsafe fn turboshaft_Create_usize_Zone_ptr_LazyDeoptOnThrow_bool_143a6(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::GetRuntimeCallDescriptor(
            zone,
            runtime_TryMigrateInstanceAndMarkMapAsMigrationTarget::kFunction,
            actual_argument_count as i32,
            runtime_TryMigrateInstanceAndMarkMapAsMigrationTarget::kProperties,
            <Flags<u32>>::base_new_T_a7beb(
                if runtime_TryMigrateInstanceAndMarkMapAsMigrationTarget::kCanTriggerLazyDeopt && caller_can_deopt {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
        );
        let can_throw: StrongAlias<CanThrowTag, bool> = if base_op_and_T_T_da37f(
            runtime_TryMigrateInstanceAndMarkMapAsMigrationTarget::kProperties,
            Operator::kNoThrow,
        )
        .base_to_u8_const_a53a3()
            != 0
        {
            StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
        } else {
            StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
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

impl runtime_Descriptor<runtime_WasmExternConvertAny> {
    #[inline]
    pub unsafe fn turboshaft_Create_usize_Zone_ptr_LazyDeoptOnThrow_bool_acf2e(
        actual_argument_count: usize,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let descriptor = Linkage::GetRuntimeCallDescriptor(
            zone,
            runtime_WasmExternConvertAny::kFunction,
            actual_argument_count as i32,
            runtime_WasmExternConvertAny::kProperties,
            <Flags<u32>>::base_new_T_a7beb(if runtime_WasmExternConvertAny::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if base_op_and_T_T_da37f(runtime_WasmExternConvertAny::kProperties, Operator::kNoThrow)
                .base_to_u8_const_a53a3()
                != 0
            {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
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
    pub messageOrMessageId: V<Smi>,
}

impl runtime_Abort_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_Smi(this, (*this).messageOrMessageId, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_Smi(
        this: *const Self,
        arg: V<Smi>,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        p3: bool,
        p4: IndexTag_0,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(args, arg.base);
    }
}

impl runtime_Abort {
    pub const kCanTriggerLazyDeopt: bool = false;

    pub const kProperties: Flags<u8> = Flags::<u8, u8> { mask_: 96, _of: std::marker::PhantomData };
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
    pub x: V<BigInt>,
    pub opcode: V<Smi>,
}

impl runtime_BigIntUnaryOp_Arguments {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_BigInt(this, (*this).x, args, must_be_nullopt, tag);
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn CollectArguments_IndexTag_1(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::CollectArgumentsImpl_V_Smi(this, (*this).opcode, args, must_be_nullopt, tag);
    }
}

impl runtime_BigIntUnaryOp {
    pub const kCanTriggerLazyDeopt: bool = false;

    pub const kProperties: Flags<u8> = Flags::<u8, u8> { mask_: 96, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_DateCurrentTime {
    pub _empty: u8,
}

impl runtime_DateCurrentTime {
    pub const kFunction: Runtime_FunctionId = Runtime::kDateCurrentTime;

    pub const kCanTriggerLazyDeopt: bool = false;

    pub const kProperties: Flags<u8> = Flags::<u8, u8> { mask_: 96, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_StackGuard {
    pub _empty: u8,
}

impl runtime_StackGuard {
    pub const kFunction: Runtime_FunctionId = Runtime::kStackGuard;

    pub const kCanTriggerLazyDeopt: bool = false;

    /// TODO(nicohartmann@): Verify this.
    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };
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
    pub gap: V<Smi>,
}

impl runtime_StackGuardWithGap_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_Smi(this, (*this).gap, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_Smi(
        this: *const Self,
        arg: V<Smi>,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        p3: bool,
        p4: IndexTag_0,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(args, arg.base);
    }
}

impl runtime_StackGuardWithGap {
    pub const kCanTriggerLazyDeopt: bool = true;

    /// TODO(nicohartmann@): Verify this.
    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_HandleNoHeapWritesInterrupts {
    pub _empty: u8,
}

impl runtime_HandleNoHeapWritesInterrupts {
    pub const kFunction: Runtime_FunctionId = Runtime::kHandleNoHeapWritesInterrupts;

    pub const kCanTriggerLazyDeopt: bool = true;

    pub const kProperties: Flags<u8> = Flags::<u8, u8> { mask_: Operator::kNoWrite, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_PropagateException {
    pub _empty: u8,
}

impl runtime_PropagateException {
    pub const kFunction: Runtime_FunctionId = Runtime::kPropagateException;

    pub const kCanTriggerLazyDeopt: bool = true;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };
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
    pub exception: V<Object>,
}

impl runtime_ReThrow_Arguments {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_Object(this, (*this).exception, args, must_be_nullopt, tag);
    }
}

impl runtime_ReThrow {
    pub const kCanTriggerLazyDeopt: bool = false;

    pub const kProperties: Flags<u8> = Flags::<u8, u8> { mask_: Operator::kNoThrow, _of: std::marker::PhantomData };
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
    pub string: V<String_>,
    pub index: V_Number,
}

impl runtime_StringCharCodeAt_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_String_(this, (*this).string, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_String_(
        this: *const Self,
        arg: V<String_>,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        p3: bool,
        p4: IndexTag_0,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(args, arg.base);
        Self::CollectArguments_IndexTag_1(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn CollectArguments_IndexTag_1(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::CollectArgumentsImpl_V_Number(this, (*this).index, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_Number(
        this: *const Self,
        arg: V_Number,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(args, arg.base);
    }
}

impl runtime_StringCharCodeAt {
    pub const kCanTriggerLazyDeopt: bool = false;

    pub const kProperties: Flags<u8> = Flags::<u8, u8> { mask_: 96, _of: std::marker::PhantomData };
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
    pub string: V<String_>,
}

impl runtime_StringToUpperCaseIntl_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_String_(this, (*this).string, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_String_(
        this: *const Self,
        arg: V<String_>,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        p3: bool,
        p4: IndexTag_0,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(args, arg.base);
    }
}

impl runtime_StringToUpperCaseIntl {
    pub const kCanTriggerLazyDeopt: bool = true;

    pub const kProperties: Flags<u8> = Flags::<u8, u8> { mask_: 28, _of: std::marker::PhantomData };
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
    pub symbol: V<Symbol>,
}

impl runtime_SymbolDescriptiveString_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_Symbol(this, (*this).symbol, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_Symbol(
        this: *const Self,
        arg: V<Symbol>,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        p3: bool,
        p4: IndexTag_0,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(args, arg.base);
    }
}

impl runtime_SymbolDescriptiveString {
    pub const kCanTriggerLazyDeopt: bool = true;

    pub const kProperties: Flags<u8> = Flags::<u8, u8> { mask_: Operator::kNoDeopt, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_TerminateExecution {
    pub _empty: u8,
}

impl runtime_TerminateExecution {
    pub const kFunction: Runtime_FunctionId = Runtime::kTerminateExecution;

    /// Termination never resumes in JS, and Isolate::Throw does not walk frames
    /// to construct a message for termination exceptions.
    pub const kCanTriggerLazyDeopt: bool = false;

    pub const kProperties: Flags<u8> = Flags::<u8, u8> { mask_: Operator::kNoDeopt, _of: std::marker::PhantomData };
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
    pub object: V<HeapObject>,
    pub target_map: V<Map>,
}

impl runtime_TransitionElementsKind_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_HeapObject(this, (*this).object, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_HeapObject(
        this: *const Self,
        arg: V<HeapObject>,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        p3: bool,
        p4: IndexTag_0,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(args, arg.base);
        Self::CollectArguments_IndexTag_1(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn CollectArguments_IndexTag_1(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::CollectArgumentsImpl_V_Map(this, (*this).target_map, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_Map(
        this: *const Self,
        arg: V<Map>,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(args, arg.base);
    }
}

impl runtime_TransitionElementsKind {
    pub const kCanTriggerLazyDeopt: bool = false;

    pub const kProperties: Flags<u8> = Flags::<u8, u8> { mask_: 96, _of: std::marker::PhantomData };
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
    pub heap_object: V<HeapObject>,
}

impl runtime_TryMigrateInstance_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_HeapObject(this, (*this).heap_object, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_HeapObject(
        this: *const Self,
        arg: V<HeapObject>,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        p3: bool,
        p4: IndexTag_0,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(args, arg.base);
    }
}

impl runtime_TryMigrateInstance {
    pub const kCanTriggerLazyDeopt: bool = false;

    pub const kProperties: Flags<u8> = Flags::<u8, u8> { mask_: 96, _of: std::marker::PhantomData };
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
    pub heap_object: V<HeapObject>,
}

impl runtime_TryMigrateInstanceAndMarkMapAsMigrationTarget_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_HeapObject(this, (*this).heap_object, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_HeapObject(
        this: *const Self,
        arg: V<HeapObject>,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        p3: bool,
        p4: IndexTag_0,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(args, arg.base);
    }
}

impl runtime_TryMigrateInstanceAndMarkMapAsMigrationTarget {
    pub const kCanTriggerLazyDeopt: bool = false;

    pub const kProperties: Flags<u8> = Flags::<u8, u8> { mask_: 96, _of: std::marker::PhantomData };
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
    pub object: V<Object>,
}

impl runtime_ThrowAccessedUninitializedVariable_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_Object(this, (*this).object, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_Object(
        this: *const Self,
        arg: V<Object>,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        p3: bool,
        p4: IndexTag_0,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(args, arg.base);
    }
}

impl runtime_ThrowAccessedUninitializedVariable {
    pub const kCanTriggerLazyDeopt: bool = true;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_ThrowConstructorReturnedNonObject {
    pub _empty: u8,
}

impl runtime_ThrowConstructorReturnedNonObject {
    pub const kFunction: Runtime_FunctionId = Runtime::kThrowConstructorReturnedNonObject;

    pub const kCanTriggerLazyDeopt: bool = true;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };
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
    pub constructor: V<Object>,
    pub function: V<Object>,
}

impl runtime_ThrowNotSuperConstructor_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_Object(this, (*this).constructor, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_Object(
        this: *const Self,
        arg: V<Object>,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        p3: bool,
        p4: IndexTag_0,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(args, arg.base);
        Self::CollectArguments_IndexTag_1(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn CollectArguments_IndexTag_1(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::CollectArgumentsImpl_V_Object_IndexTag_1(this, (*this).function, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_Object_IndexTag_1(
        this: *const Self,
        arg: V<Object>,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(args, arg.base);
    }
}

impl runtime_ThrowNotSuperConstructor {
    pub const kCanTriggerLazyDeopt: bool = true;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_ThrowSuperAlreadyCalledError {
    pub _empty: u8,
}

impl runtime_ThrowSuperAlreadyCalledError {
    pub const kFunction: Runtime_FunctionId = Runtime::kThrowSuperAlreadyCalledError;

    pub const kCanTriggerLazyDeopt: bool = true;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_ThrowSuperNotCalled {
    pub _empty: u8,
}

impl runtime_ThrowSuperNotCalled {
    pub const kFunction: Runtime_FunctionId = Runtime::kThrowSuperNotCalled;

    pub const kCanTriggerLazyDeopt: bool = true;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };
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
    pub value: V<Object>,
}

impl runtime_ThrowCalledNonCallable_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_Object(this, (*this).value, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_Object(
        this: *const Self,
        arg: V<Object>,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        p3: bool,
        p4: IndexTag_0,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(args, arg.base);
    }
}

impl runtime_ThrowCalledNonCallable {
    pub const kCanTriggerLazyDeopt: bool = true;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_ThrowInvalidStringLength {
    pub _empty: u8,
}

impl runtime_ThrowInvalidStringLength {
    pub const kFunction: Runtime_FunctionId = Runtime::kThrowInvalidStringLength;

    pub const kCanTriggerLazyDeopt: bool = true;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };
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
    pub template_index: V<Smi>,
    pub arg0: OptionalV<Object>,
    pub arg1: OptionalV<Object>,
    pub arg2: OptionalV<Object>,
}

#[cfg(feature = "unittests")]
impl runtime_ThrowTypeError_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_Smi(this, (*this).template_index, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArguments_IndexTag_1(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::CollectArgumentsImpl_OptionalV_Object(this, (*this).arg0, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArguments_IndexTag_2(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<2>,
    ) {
        Self::CollectArgumentsImpl_OptionalV_Object_IndexTag_2(this, (*this).arg1, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArguments_IndexTag_3(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<3>,
    ) {
        Self::CollectArgumentsImpl_OptionalV_Object_IndexTag_3(this, (*this).arg2, args, must_be_nullopt, tag);
    }
}

impl runtime_ThrowTypeError {
    pub const kCanTriggerLazyDeopt: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };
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
    pub shared_function_info: V<SharedFunctionInfo>,
    pub feedback_cell: V<FeedbackCell>,
}

impl runtime_NewClosure_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_SharedFunctionInfo(this, (*this).shared_function_info, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_SharedFunctionInfo(
        this: *const Self,
        arg: V<SharedFunctionInfo>,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        p3: bool,
        p4: IndexTag_0,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(args, arg.base);
        Self::CollectArguments_IndexTag_1(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn CollectArguments_IndexTag_1(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::CollectArgumentsImpl_V_FeedbackCell(this, (*this).feedback_cell, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_FeedbackCell(
        this: *const Self,
        arg: V<FeedbackCell>,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(args, arg.base);
    }
}

impl runtime_NewClosure {
    pub const kCanTriggerLazyDeopt: bool = false;

    pub const kProperties: Flags<u8> = Flags::<u8, u8> { mask_: Operator::kNoThrow, _of: std::marker::PhantomData };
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
    pub object: V<Object>,
    pub prototype: V<Object>,
}

impl runtime_HasInPrototypeChain_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_Object(this, (*this).object, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_Object(
        this: *const Self,
        arg: V<Object>,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        p3: bool,
        p4: IndexTag_0,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(args, arg.base);
        Self::CollectArguments_IndexTag_1(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn CollectArguments_IndexTag_1(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::CollectArgumentsImpl_V_Object_IndexTag_1(this, (*this).prototype, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_Object_IndexTag_1(
        this: *const Self,
        arg: V<Object>,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(args, arg.base);
    }
}

impl runtime_HasInPrototypeChain {
    pub const kCanTriggerLazyDeopt: bool = true;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runtime_MajorGCForCompilerTesting {
    pub _empty: u8,
}

impl runtime_MajorGCForCompilerTesting {
    pub const kFunction: Runtime_FunctionId = Runtime::kMajorGCForCompilerTesting;

    /// A GC never triggers a lazy deoptimization for the topmost optimized
    /// frame.
    pub const kCanTriggerLazyDeopt: bool = false;

    pub const kProperties: Flags<u8> = Flags::<u8, u8> { mask_: Operator::kFoldable, _of: std::marker::PhantomData };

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
    pub input: V<Object>,
}

impl runtime_ArrayIsArray_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_Object(this, (*this).input, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_Object(
        this: *const Self,
        arg: V<Object>,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        p3: bool,
        p4: IndexTag_0,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(args, arg.base);
    }
}

impl runtime_ArrayIsArray {
    /// TODO(dmercadier): check if this can really lazy deopt.
    pub const kCanTriggerLazyDeopt: bool = true;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };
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
    pub object: V<Object>,
}

impl runtime_WasmExternConvertAny_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_Object(this, (*this).object, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_Object(
        this: *const Self,
        arg: V<Object>,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        p3: bool,
        p4: IndexTag_0,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(args, arg.base);
    }
}

impl runtime_WasmExternConvertAny {
    pub const kCanTriggerLazyDeopt: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kEliminatable, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 21 },
        consumes: EffectDimensions { bits: 101 },
        bits: 7,
        unused_padding_2: 0,
    };
}
