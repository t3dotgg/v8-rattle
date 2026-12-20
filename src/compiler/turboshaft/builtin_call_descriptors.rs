// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/builtin-call-descriptors.h

use crate::builtin_definitions::builtin;
use crate::opaque::{CanThrowTag, LazyDeoptOnThrowTag};
use crate::src::base::flags::{Flags, base_op_and_T_T_da37f};
use crate::src::base::small_vector::base_SmallVector_fb147;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::common::globals::StubCallMode;
use crate::src::compiler::js_operator::JSWasmCallParameters;
use crate::src::compiler::linkage::{CallDescriptor, Linkage};
use crate::src::compiler::operator::Operator;
use crate::src::compiler::turboshaft::call_descriptors_util::{IndexTag, IndexTag_0};
use crate::src::compiler::turboshaft::index::{
    FloatWithBits, OpIndex, V, V_Number, V_Union_String__Undefined, WordWithBits,
};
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
use crate::src::objects::string::String_;
use crate::src::objects::turbofan_types::TurbofanType;
use crate::src::objects::union::{JSAnyNotNumber, Union_Smi_HeapNumber_667a};
use crate::src::wasm::wasm_objects::WasmTrustedInstanceData;
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_Descriptor<Derived> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Derived>,
}

impl builtin_Descriptor<builtin_Add> {
    #[inline]
    pub unsafe fn turboshaft_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_d4ff9(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(builtin_Add::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(if builtin_Add::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            builtin_Add::kProperties,
            call_mode,
        );
        let can_throw = base_op_and_T_T_da37f(builtin_Add::kProperties, Operator::kNoThrow).base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl builtin_Descriptor<builtin_BitwiseAnd> {
    #[inline]
    pub unsafe fn turboshaft_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_fbbe6(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(builtin_BitwiseAnd::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(if builtin_BitwiseAnd::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            builtin_BitwiseAnd::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(builtin_BitwiseAnd::kProperties, Operator::kNoThrow).base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl builtin_Descriptor<builtin_BitwiseNot> {
    #[inline]
    pub unsafe fn turboshaft_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_27b6d(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(builtin_BitwiseNot::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(if builtin_BitwiseNot::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            builtin_BitwiseNot::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(builtin_BitwiseNot::kProperties, Operator::kNoThrow).base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl builtin_Descriptor<builtin_BitwiseOr> {
    #[inline]
    pub unsafe fn turboshaft_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_c2ed9(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(builtin_BitwiseOr::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(if builtin_BitwiseOr::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            builtin_BitwiseOr::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(builtin_BitwiseOr::kProperties, Operator::kNoThrow).base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl builtin_Descriptor<builtin_BitwiseXor> {
    #[inline]
    pub unsafe fn turboshaft_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_e05a3(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(builtin_BitwiseXor::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(if builtin_BitwiseXor::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            builtin_BitwiseXor::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(builtin_BitwiseXor::kProperties, Operator::kNoThrow).base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl builtin_Descriptor<builtin_CheckMaglevType> {
    #[inline]
    pub unsafe fn turboshaft_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_85b47(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(builtin_CheckMaglevType::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(if builtin_CheckMaglevType::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            builtin_CheckMaglevType::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(builtin_CheckMaglevType::kProperties, Operator::kNoThrow).base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl builtin_Descriptor<builtin_CheckTurbofanType> {
    #[inline]
    pub unsafe fn turboshaft_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_6cd2d(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(builtin_CheckTurbofanType::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(if builtin_CheckTurbofanType::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            builtin_CheckTurbofanType::kProperties,
            call_mode,
        );
        let can_throw = base_op_and_T_T_da37f(builtin_CheckTurbofanType::kProperties, Operator::kNoThrow)
            .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl builtin_Descriptor<builtin_CopyFastSmiOrObjectElements> {
    #[inline]
    pub unsafe fn turboshaft_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_ca01c(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(builtin_CopyFastSmiOrObjectElements::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if builtin_CopyFastSmiOrObjectElements::kCanTriggerLazyDeopt && caller_can_deopt {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            builtin_CopyFastSmiOrObjectElements::kProperties,
            call_mode,
        );
        let can_throw = base_op_and_T_T_da37f(builtin_CopyFastSmiOrObjectElements::kProperties, Operator::kNoThrow)
            .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl<const N: i32> builtin_Descriptor<builtin_CreateFunctionContext<N>> {
    #[inline]
    pub unsafe fn turboshaft_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_bcba1<const M: i32>(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(M);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(if turboshaft_kCanTriggerLazyDeopt_62c02 && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            turboshaft_kProperties_81d2a,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(turboshaft_kProperties_81d2a, Operator::kNoThrow).base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl builtin_Descriptor<builtin_Decrement> {
    #[inline]
    pub unsafe fn turboshaft_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_8684d(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(builtin_Decrement::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(if builtin_Decrement::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            builtin_Decrement::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(builtin_Decrement::kProperties, Operator::kNoThrow).base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl builtin_Descriptor<builtin_DetachContextCell> {
    #[inline]
    pub unsafe fn turboshaft_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_1eea4(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(builtin_DetachContextCell::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(if builtin_DetachContextCell::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            builtin_DetachContextCell::kProperties,
            call_mode,
        );
        let can_throw = base_op_and_T_T_da37f(builtin_DetachContextCell::kProperties, Operator::kNoThrow)
            .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl builtin_Descriptor<builtin_Divide> {
    #[inline]
    pub unsafe fn turboshaft_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_dd049(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(builtin_Divide::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(if builtin_Divide::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            builtin_Divide::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(builtin_Divide::kProperties, Operator::kNoThrow).base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl builtin_Descriptor<builtin_Equal> {
    #[inline]
    pub unsafe fn turboshaft_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_005de(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(builtin_Equal::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(if builtin_Equal::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            builtin_Equal::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(builtin_Equal::kProperties, Operator::kNoThrow).base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl builtin_Descriptor<builtin_Exponentiate> {
    #[inline]
    pub unsafe fn turboshaft_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_70334(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(builtin_Exponentiate::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(if builtin_Exponentiate::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            builtin_Exponentiate::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(builtin_Exponentiate::kProperties, Operator::kNoThrow).base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl builtin_Descriptor<builtin_FastNewClosure> {
    #[inline]
    pub unsafe fn turboshaft_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_b3252(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(builtin_FastNewClosure::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(if builtin_FastNewClosure::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            builtin_FastNewClosure::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(builtin_FastNewClosure::kProperties, Operator::kNoThrow).base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl<const N: i32> builtin_Descriptor<builtin_FindOrderedHashEntry<N>> {
    #[inline]
    pub unsafe fn turboshaft_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_b0291<const M: i32>(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(M);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(if turboshaft_kCanTriggerLazyDeopt_ef2d7 && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            turboshaft_kProperties_a4298,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(turboshaft_kProperties_a4298, Operator::kNoThrow).base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl builtin_Descriptor<builtin_Float64ToString> {
    #[inline]
    pub unsafe fn turboshaft_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_f2c0b(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(builtin_Float64ToString::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(if builtin_Float64ToString::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            builtin_Float64ToString::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(builtin_Float64ToString::kProperties, Operator::kNoThrow).base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl builtin_Descriptor<builtin_GreaterThan> {
    #[inline]
    pub unsafe fn turboshaft_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_9fd1f(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(builtin_GreaterThan::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(if builtin_GreaterThan::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            builtin_GreaterThan::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(builtin_GreaterThan::kProperties, Operator::kNoThrow).base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl builtin_Descriptor<builtin_GreaterThanOrEqual> {
    #[inline]
    pub unsafe fn turboshaft_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_c131f(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(builtin_GreaterThanOrEqual::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(if builtin_GreaterThanOrEqual::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            builtin_GreaterThanOrEqual::kProperties,
            call_mode,
        );
        let can_throw = base_op_and_T_T_da37f(builtin_GreaterThanOrEqual::kProperties, Operator::kNoThrow)
            .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl<const N: i32> builtin_Descriptor<builtin_GrowFastElements<N>> {
    #[inline]
    pub unsafe fn turboshaft_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_08c8b<const M: i32>(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(M);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(if turboshaft_kCanTriggerLazyDeopt_9083b && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            turboshaft_kProperties_65c3d,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(turboshaft_kProperties_65c3d, Operator::kNoThrow).base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl builtin_Descriptor<builtin_Increment> {
    #[inline]
    pub unsafe fn turboshaft_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_ba77b(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(builtin_Increment::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(if builtin_Increment::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            builtin_Increment::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(builtin_Increment::kProperties, Operator::kNoThrow).base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl builtin_Descriptor<builtin_Int32ToString> {
    #[inline]
    pub unsafe fn turboshaft_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_78f20(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(builtin_Int32ToString::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(if builtin_Int32ToString::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            builtin_Int32ToString::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(builtin_Int32ToString::kProperties, Operator::kNoThrow).base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl builtin_Descriptor<builtin_LessThan> {
    #[inline]
    pub unsafe fn turboshaft_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_6209b(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(builtin_LessThan::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(if builtin_LessThan::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            builtin_LessThan::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(builtin_LessThan::kProperties, Operator::kNoThrow).base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl builtin_Descriptor<builtin_LessThanOrEqual> {
    #[inline]
    pub unsafe fn turboshaft_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_33b3f(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(builtin_LessThanOrEqual::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(if builtin_LessThanOrEqual::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            builtin_LessThanOrEqual::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(builtin_LessThanOrEqual::kProperties, Operator::kNoThrow).base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl builtin_Descriptor<builtin_LoadIC> {
    #[inline]
    pub unsafe fn turboshaft_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_649a7(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(builtin_LoadIC::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(if builtin_LoadIC::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            builtin_LoadIC::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(builtin_LoadIC::kProperties, Operator::kNoThrow).base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl builtin_Descriptor<builtin_LoadSuperIC> {
    #[inline]
    pub unsafe fn turboshaft_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_ada62(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(builtin_LoadSuperIC::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(if builtin_LoadSuperIC::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            builtin_LoadSuperIC::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(builtin_LoadSuperIC::kProperties, Operator::kNoThrow).base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl builtin_Descriptor<builtin_Modulus> {
    #[inline]
    pub unsafe fn turboshaft_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_38c4a(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(builtin_Modulus::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(if builtin_Modulus::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            builtin_Modulus::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(builtin_Modulus::kProperties, Operator::kNoThrow).base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl builtin_Descriptor<builtin_Multiply> {
    #[inline]
    pub unsafe fn turboshaft_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_99286(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(builtin_Multiply::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(if builtin_Multiply::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            builtin_Multiply::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(builtin_Multiply::kProperties, Operator::kNoThrow).base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl builtin_Descriptor<builtin_Negate> {
    #[inline]
    pub unsafe fn turboshaft_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_5ba1d(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(builtin_Negate::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(if builtin_Negate::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            builtin_Negate::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(builtin_Negate::kProperties, Operator::kNoThrow).base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl<const N: i32> builtin_Descriptor<builtin_NewArgumentsElements<N>> {
    #[inline]
    pub unsafe fn turboshaft_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_4167f<const M: i32>(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(M);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(if turboshaft_kCanTriggerLazyDeopt_7fbe1 && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            turboshaft_kProperties_1fbf0,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(turboshaft_kProperties_1fbf0, Operator::kNoThrow).base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl builtin_Descriptor<builtin_NumberToString> {
    #[inline]
    pub unsafe fn turboshaft_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_404ef(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(builtin_NumberToString::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(if builtin_NumberToString::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            builtin_NumberToString::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(builtin_NumberToString::kProperties, Operator::kNoThrow).base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl builtin_Descriptor<builtin_PlainPrimitiveToNumber> {
    #[inline]
    pub unsafe fn turboshaft_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_127bd(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(builtin_PlainPrimitiveToNumber::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if builtin_PlainPrimitiveToNumber::kCanTriggerLazyDeopt && caller_can_deopt {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            builtin_PlainPrimitiveToNumber::kProperties,
            call_mode,
        );
        let can_throw = base_op_and_T_T_da37f(builtin_PlainPrimitiveToNumber::kProperties, Operator::kNoThrow)
            .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl builtin_Descriptor<builtin_SameValue> {
    #[inline]
    pub unsafe fn turboshaft_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_80fa7(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(builtin_SameValue::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(if builtin_SameValue::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            builtin_SameValue::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(builtin_SameValue::kProperties, Operator::kNoThrow).base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl builtin_Descriptor<builtin_SameValueNumbersOnly> {
    #[inline]
    pub unsafe fn turboshaft_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_b2629(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(builtin_SameValueNumbersOnly::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(if builtin_SameValueNumbersOnly::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            builtin_SameValueNumbersOnly::kProperties,
            call_mode,
        );
        let can_throw = base_op_and_T_T_da37f(builtin_SameValueNumbersOnly::kProperties, Operator::kNoThrow)
            .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl builtin_Descriptor<builtin_ShiftLeft> {
    #[inline]
    pub unsafe fn turboshaft_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_76d60(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(builtin_ShiftLeft::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(if builtin_ShiftLeft::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            builtin_ShiftLeft::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(builtin_ShiftLeft::kProperties, Operator::kNoThrow).base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl builtin_Descriptor<builtin_ShiftRight> {
    #[inline]
    pub unsafe fn turboshaft_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_4a066(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(builtin_ShiftRight::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(if builtin_ShiftRight::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            builtin_ShiftRight::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(builtin_ShiftRight::kProperties, Operator::kNoThrow).base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl builtin_Descriptor<builtin_ShiftRightLogical> {
    #[inline]
    pub unsafe fn turboshaft_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_93c5d(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(builtin_ShiftRightLogical::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(if builtin_ShiftRightLogical::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            builtin_ShiftRightLogical::kProperties,
            call_mode,
        );
        let can_throw = base_op_and_T_T_da37f(builtin_ShiftRightLogical::kProperties, Operator::kNoThrow)
            .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl builtin_Descriptor<builtin_SmiToString> {
    #[inline]
    pub unsafe fn turboshaft_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_3eca7(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(builtin_SmiToString::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(if builtin_SmiToString::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            builtin_SmiToString::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(builtin_SmiToString::kProperties, Operator::kNoThrow).base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl builtin_Descriptor<builtin_StrictEqual> {
    #[inline]
    pub unsafe fn turboshaft_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_23b96(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(builtin_StrictEqual::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(if builtin_StrictEqual::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            builtin_StrictEqual::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(builtin_StrictEqual::kProperties, Operator::kNoThrow).base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl builtin_Descriptor<builtin_StringAdd_NoMapCheck> {
    #[inline]
    pub unsafe fn turboshaft_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_4f310(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(builtin_StringAdd_NoMapCheck::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(if builtin_StringAdd_NoMapCheck::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            builtin_StringAdd_NoMapCheck::kProperties,
            call_mode,
        );
        let can_throw = base_op_and_T_T_da37f(builtin_StringAdd_NoMapCheck::kProperties, Operator::kNoThrow)
            .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl<const N: i32> builtin_Descriptor<builtin_StringComparison<N>> {
    #[inline]
    pub unsafe fn turboshaft_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_223fb<const M: i32>(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(M);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(if turboshaft_kCanTriggerLazyDeopt_b84e7 && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            turboshaft_kProperties_aef9a,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(turboshaft_kProperties_aef9a, Operator::kNoThrow).base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl builtin_Descriptor<builtin_StringEqual> {
    #[inline]
    pub unsafe fn turboshaft_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_ece66(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(builtin_StringEqual::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(if builtin_StringEqual::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            builtin_StringEqual::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(builtin_StringEqual::kProperties, Operator::kNoThrow).base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl builtin_Descriptor<builtin_StringFastLocaleCompare> {
    #[inline]
    pub unsafe fn turboshaft_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_38b89(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(builtin_StringFastLocaleCompare::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if builtin_StringFastLocaleCompare::kCanTriggerLazyDeopt && caller_can_deopt {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            builtin_StringFastLocaleCompare::kProperties,
            call_mode,
        );
        let can_throw = base_op_and_T_T_da37f(builtin_StringFastLocaleCompare::kProperties, Operator::kNoThrow)
            .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl builtin_Descriptor<builtin_StringFromCodePointAt> {
    #[inline]
    pub unsafe fn turboshaft_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_cb666(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(builtin_StringFromCodePointAt::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if builtin_StringFromCodePointAt::kCanTriggerLazyDeopt && caller_can_deopt {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            builtin_StringFromCodePointAt::kProperties,
            call_mode,
        );
        let can_throw = base_op_and_T_T_da37f(builtin_StringFromCodePointAt::kProperties, Operator::kNoThrow)
            .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl builtin_Descriptor<builtin_StringIndexOf> {
    #[inline]
    pub unsafe fn turboshaft_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_d3f46(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(builtin_StringIndexOf::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(if builtin_StringIndexOf::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            builtin_StringIndexOf::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(builtin_StringIndexOf::kProperties, Operator::kNoThrow).base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl builtin_Descriptor<builtin_StringSubstring> {
    #[inline]
    pub unsafe fn turboshaft_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_91920(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(builtin_StringSubstring::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(if builtin_StringSubstring::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            builtin_StringSubstring::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(builtin_StringSubstring::kProperties, Operator::kNoThrow).base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl builtin_Descriptor<builtin_StringToLowerCaseIntl> {
    #[inline]
    pub unsafe fn turboshaft_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_1cf18(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(builtin_StringToLowerCaseIntl::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if builtin_StringToLowerCaseIntl::kCanTriggerLazyDeopt && caller_can_deopt {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            builtin_StringToLowerCaseIntl::kProperties,
            call_mode,
        );
        let can_throw = base_op_and_T_T_da37f(builtin_StringToLowerCaseIntl::kProperties, Operator::kNoThrow)
            .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl builtin_Descriptor<builtin_StringToNumber> {
    #[inline]
    pub unsafe fn turboshaft_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_3b479(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(builtin_StringToNumber::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(if builtin_StringToNumber::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            builtin_StringToNumber::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(builtin_StringToNumber::kProperties, Operator::kNoThrow).base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl builtin_Descriptor<builtin_Subtract> {
    #[inline]
    pub unsafe fn turboshaft_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_3ff26(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(builtin_Subtract::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(if builtin_Subtract::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            builtin_Subtract::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(builtin_Subtract::kProperties, Operator::kNoThrow).base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl builtin_Descriptor<builtin_ToBoolean> {
    #[inline]
    pub unsafe fn turboshaft_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_0872d(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(builtin_ToBoolean::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(if builtin_ToBoolean::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            builtin_ToBoolean::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(builtin_ToBoolean::kProperties, Operator::kNoThrow).base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl builtin_Descriptor<builtin_ToNumber> {
    #[inline]
    pub unsafe fn turboshaft_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_82626(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(builtin_ToNumber::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(if builtin_ToNumber::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            builtin_ToNumber::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(builtin_ToNumber::kProperties, Operator::kNoThrow).base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl builtin_Descriptor<builtin_ToNumeric> {
    #[inline]
    pub unsafe fn turboshaft_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_51aba(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(builtin_ToNumeric::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(if builtin_ToNumeric::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            builtin_ToNumeric::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(builtin_ToNumeric::kProperties, Operator::kNoThrow).base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl builtin_Descriptor<builtin_ToObject> {
    #[inline]
    pub unsafe fn turboshaft_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_e677c(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(builtin_ToObject::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(if builtin_ToObject::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            builtin_ToObject::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(builtin_ToObject::kProperties, Operator::kNoThrow).base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl builtin_Descriptor<builtin_ToString> {
    #[inline]
    pub unsafe fn turboshaft_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_f9991(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(builtin_ToString::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(if builtin_ToString::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            builtin_ToString::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(builtin_ToString::kProperties, Operator::kNoThrow).base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl builtin_Descriptor<builtin_Typeof> {
    #[inline]
    pub unsafe fn turboshaft_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_20756(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(builtin_Typeof::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(if builtin_Typeof::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            builtin_Typeof::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(builtin_Typeof::kProperties, Operator::kNoThrow).base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl builtin_Descriptor<builtin_WasmRefFunc> {
    #[inline]
    pub unsafe fn turboshaft_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_989d3(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(builtin_WasmRefFunc::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(if builtin_WasmRefFunc::kCanTriggerLazyDeopt && caller_can_deopt {
                CallDescriptor::kNeedsFrameState
            } else {
                CallDescriptor::kNoFlags
            }),
            builtin_WasmRefFunc::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(builtin_WasmRefFunc::kProperties, Operator::kNoThrow).base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl builtin_Descriptor<builtin_WasmTypeAssertionFailed> {
    #[inline]
    pub unsafe fn turboshaft_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_889d7(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(builtin_WasmTypeAssertionFailed::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if builtin_WasmTypeAssertionFailed::kCanTriggerLazyDeopt && caller_can_deopt {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            builtin_WasmTypeAssertionFailed::kProperties,
            call_mode,
        );
        let can_throw = base_op_and_T_T_da37f(builtin_WasmTypeAssertionFailed::kProperties, Operator::kNoThrow)
            .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl builtin_Descriptor<builtin_WeakMapLookupHashIndex> {
    #[inline]
    pub unsafe fn turboshaft_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_228d6(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_can_deopt: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(builtin_WeakMapLookupHashIndex::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if builtin_WeakMapLookupHashIndex::kCanTriggerLazyDeopt && caller_can_deopt {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            builtin_WeakMapLookupHashIndex::kProperties,
            call_mode,
        );
        let can_throw = base_op_and_T_T_da37f(builtin_WeakMapLookupHashIndex::kProperties, Operator::kNoThrow)
            .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_CheckTurbofanType {
    pub _empty: u8,
}

impl builtin_CheckTurbofanType {
    pub const kFunction: Builtin = builtin::CheckTurbofanType;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_CheckTurbofanType_Arguments {
    pub value: V<Object>,
    pub expected_type: V<TurbofanType>,
    pub node_id: V<Smi>,
}

impl builtin_CheckTurbofanType_Arguments {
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
        Self::CollectArguments_IndexTag_1(this, args, false, IndexTag::<1> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn CollectArguments_IndexTag_1(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::CollectArgumentsImpl_V_TurbofanType(this, (*this).expected_type, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_TurbofanType(
        this: *const Self,
        arg: V<TurbofanType>,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(args, arg.base);
        Self::CollectArguments_IndexTag_2(this, args, false, IndexTag::<2> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn CollectArguments_IndexTag_2(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<2>,
    ) {
        Self::CollectArgumentsImpl_V_Smi(this, (*this).node_id, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_Smi(
        this: *const Self,
        arg: V<Smi>,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<2>,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(args, arg.base);
    }
}

impl builtin_CheckTurbofanType {
    pub const kCanTriggerLazyDeopt: bool = false;

    pub const kProperties: Flags<u8> = Flags::<u8, u8> { mask_: 96, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 3 },
        consumes: EffectDimensions { bits: 76 },
        bits: 4,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_CheckMaglevType {
    pub _empty: u8,
}

impl builtin_CheckMaglevType {
    pub const kFunction: Builtin = builtin::CheckMaglevType;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_CheckMaglevType_Arguments {
    pub object: V<Object>,
    pub type_: V<Smi>,
}

impl builtin_CheckMaglevType_Arguments {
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
        Self::CollectArgumentsImpl_V_Smi(this, (*this).type_, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_Smi(
        this: *const Self,
        arg: V<Smi>,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(args, arg.base);
    }
}

impl builtin_CheckMaglevType {
    pub const kCanTriggerLazyDeopt: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 3 },
        consumes: EffectDimensions { bits: 76 },
        bits: 4,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_Add {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_Add_Arguments {
    pub left: V<Object>,
    pub right: V<Object>,
}

impl builtin_Add_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_Object(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArguments_IndexTag_1(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::CollectArgumentsImpl_V_Object_IndexTag_1(this, (*this).right, args, must_be_nullopt, tag);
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

impl builtin_Add {
    pub const kCanTriggerLazyDeopt: bool = true;

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const kFunction: Builtin = builtin::Add;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_BitwiseAnd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_BitwiseAnd_Arguments {
    pub left: V<Object>,
    pub right: V<Object>,
}

impl builtin_BitwiseAnd_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_Object(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArguments_IndexTag_1(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::CollectArgumentsImpl_V_Object_IndexTag_1(this, (*this).right, args, must_be_nullopt, tag);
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

impl builtin_BitwiseAnd {
    pub const kCanTriggerLazyDeopt: bool = true;

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const kFunction: Builtin = builtin::BitwiseAnd;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_BitwiseOr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_BitwiseOr_Arguments {
    pub left: V<Object>,
    pub right: V<Object>,
}

impl builtin_BitwiseOr_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_Object(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArguments_IndexTag_1(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::CollectArgumentsImpl_V_Object_IndexTag_1(this, (*this).right, args, must_be_nullopt, tag);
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

impl builtin_BitwiseOr {
    pub const kCanTriggerLazyDeopt: bool = true;

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const kFunction: Builtin = builtin::BitwiseOr;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_BitwiseXor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_BitwiseXor_Arguments {
    pub left: V<Object>,
    pub right: V<Object>,
}

impl builtin_BitwiseXor_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_Object(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArguments_IndexTag_1(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::CollectArgumentsImpl_V_Object_IndexTag_1(this, (*this).right, args, must_be_nullopt, tag);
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

impl builtin_BitwiseXor {
    pub const kCanTriggerLazyDeopt: bool = true;

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const kFunction: Builtin = builtin::BitwiseXor;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_Divide {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_Divide_Arguments {
    pub left: V<Object>,
    pub right: V<Object>,
}

impl builtin_Divide_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_Object(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArguments_IndexTag_1(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::CollectArgumentsImpl_V_Object_IndexTag_1(this, (*this).right, args, must_be_nullopt, tag);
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

impl builtin_Divide {
    pub const kCanTriggerLazyDeopt: bool = true;

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const kFunction: Builtin = builtin::Divide;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_Equal {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_Equal_Arguments {
    pub left: V<Object>,
    pub right: V<Object>,
}

impl builtin_Equal_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_Object(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArguments_IndexTag_1(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::CollectArgumentsImpl_V_Object_IndexTag_1(this, (*this).right, args, must_be_nullopt, tag);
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

impl builtin_Equal {
    pub const kCanTriggerLazyDeopt: bool = true;

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const kFunction: Builtin = builtin::Equal;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_Exponentiate {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_Exponentiate_Arguments {
    pub left: V<Object>,
    pub right: V<Object>,
}

impl builtin_Exponentiate_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_Object(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArguments_IndexTag_1(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::CollectArgumentsImpl_V_Object_IndexTag_1(this, (*this).right, args, must_be_nullopt, tag);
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

impl builtin_Exponentiate {
    pub const kCanTriggerLazyDeopt: bool = true;

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const kFunction: Builtin = builtin::Exponentiate;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_GreaterThan {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_GreaterThan_Arguments {
    pub left: V<Object>,
    pub right: V<Object>,
}

impl builtin_GreaterThan_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_Object(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArguments_IndexTag_1(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::CollectArgumentsImpl_V_Object_IndexTag_1(this, (*this).right, args, must_be_nullopt, tag);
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

impl builtin_GreaterThan {
    pub const kCanTriggerLazyDeopt: bool = true;

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const kFunction: Builtin = builtin::GreaterThan;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_GreaterThanOrEqual {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_GreaterThanOrEqual_Arguments {
    pub left: V<Object>,
    pub right: V<Object>,
}

impl builtin_GreaterThanOrEqual_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_Object(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArguments_IndexTag_1(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::CollectArgumentsImpl_V_Object_IndexTag_1(this, (*this).right, args, must_be_nullopt, tag);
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

impl builtin_GreaterThanOrEqual {
    pub const kCanTriggerLazyDeopt: bool = true;

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const kFunction: Builtin = builtin::GreaterThanOrEqual;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_LessThan {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_LessThan_Arguments {
    pub left: V<Object>,
    pub right: V<Object>,
}

impl builtin_LessThan_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_Object(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArguments_IndexTag_1(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::CollectArgumentsImpl_V_Object_IndexTag_1(this, (*this).right, args, must_be_nullopt, tag);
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

impl builtin_LessThan {
    pub const kCanTriggerLazyDeopt: bool = true;

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const kFunction: Builtin = builtin::LessThan;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_LessThanOrEqual {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_LessThanOrEqual_Arguments {
    pub left: V<Object>,
    pub right: V<Object>,
}

impl builtin_LessThanOrEqual_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_Object(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArguments_IndexTag_1(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::CollectArgumentsImpl_V_Object_IndexTag_1(this, (*this).right, args, must_be_nullopt, tag);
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

impl builtin_LessThanOrEqual {
    pub const kCanTriggerLazyDeopt: bool = true;

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const kFunction: Builtin = builtin::LessThanOrEqual;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_Modulus {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_Modulus_Arguments {
    pub left: V<Object>,
    pub right: V<Object>,
}

impl builtin_Modulus_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_Object(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArguments_IndexTag_1(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::CollectArgumentsImpl_V_Object_IndexTag_1(this, (*this).right, args, must_be_nullopt, tag);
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

impl builtin_Modulus {
    pub const kCanTriggerLazyDeopt: bool = true;

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const kFunction: Builtin = builtin::Modulus;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_Multiply {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_Multiply_Arguments {
    pub left: V<Object>,
    pub right: V<Object>,
}

impl builtin_Multiply_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_Object(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArguments_IndexTag_1(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::CollectArgumentsImpl_V_Object_IndexTag_1(this, (*this).right, args, must_be_nullopt, tag);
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

impl builtin_Multiply {
    pub const kCanTriggerLazyDeopt: bool = true;

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const kFunction: Builtin = builtin::Multiply;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_ShiftLeft {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_ShiftLeft_Arguments {
    pub left: V<Object>,
    pub right: V<Object>,
}

impl builtin_ShiftLeft_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_Object(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArguments_IndexTag_1(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::CollectArgumentsImpl_V_Object_IndexTag_1(this, (*this).right, args, must_be_nullopt, tag);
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

impl builtin_ShiftLeft {
    pub const kCanTriggerLazyDeopt: bool = true;

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const kFunction: Builtin = builtin::ShiftLeft;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_ShiftRight {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_ShiftRight_Arguments {
    pub left: V<Object>,
    pub right: V<Object>,
}

impl builtin_ShiftRight_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_Object(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArguments_IndexTag_1(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::CollectArgumentsImpl_V_Object_IndexTag_1(this, (*this).right, args, must_be_nullopt, tag);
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

impl builtin_ShiftRight {
    pub const kCanTriggerLazyDeopt: bool = true;

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const kFunction: Builtin = builtin::ShiftRight;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_ShiftRightLogical {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_ShiftRightLogical_Arguments {
    pub left: V<Object>,
    pub right: V<Object>,
}

impl builtin_ShiftRightLogical_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_Object(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArguments_IndexTag_1(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::CollectArgumentsImpl_V_Object_IndexTag_1(this, (*this).right, args, must_be_nullopt, tag);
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

impl builtin_ShiftRightLogical {
    pub const kCanTriggerLazyDeopt: bool = true;

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const kFunction: Builtin = builtin::ShiftRightLogical;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_StrictEqual {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_StrictEqual_Arguments {
    pub left: V<Object>,
    pub right: V<Object>,
}

impl builtin_StrictEqual_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_Object(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArguments_IndexTag_1(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::CollectArgumentsImpl_V_Object_IndexTag_1(this, (*this).right, args, must_be_nullopt, tag);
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

impl builtin_StrictEqual {
    pub const kCanTriggerLazyDeopt: bool = true;

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const kFunction: Builtin = builtin::StrictEqual;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_Subtract {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_Subtract_Arguments {
    pub left: V<Object>,
    pub right: V<Object>,
}

impl builtin_Subtract_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_Object(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArguments_IndexTag_1(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<1>,
    ) {
        Self::CollectArgumentsImpl_V_Object_IndexTag_1(this, (*this).right, args, must_be_nullopt, tag);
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

impl builtin_Subtract {
    pub const kCanTriggerLazyDeopt: bool = true;

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const kFunction: Builtin = builtin::Subtract;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_BitwiseNot {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_BitwiseNot_Arguments {
    pub input: V<Object>,
}

impl builtin_BitwiseNot_Arguments {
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

impl builtin_BitwiseNot {
    pub const kCanTriggerLazyDeopt: bool = true;

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const kFunction: Builtin = builtin::BitwiseNot;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_Decrement {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_Decrement_Arguments {
    pub input: V<Object>,
}

impl builtin_Decrement_Arguments {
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

impl builtin_Decrement {
    pub const kCanTriggerLazyDeopt: bool = true;

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const kFunction: Builtin = builtin::Decrement;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_Increment {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_Increment_Arguments {
    pub input: V<Object>,
}

impl builtin_Increment_Arguments {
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

impl builtin_Increment {
    pub const kCanTriggerLazyDeopt: bool = true;

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const kFunction: Builtin = builtin::Increment;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_Negate {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_Negate_Arguments {
    pub input: V<Object>,
}

impl builtin_Negate_Arguments {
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

impl builtin_Negate {
    pub const kCanTriggerLazyDeopt: bool = true;

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };

    pub const kFunction: Builtin = builtin::Negate;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_DetachContextCell {
    pub _empty: u8,
}

impl builtin_DetachContextCell {
    pub const kFunction: Builtin = builtin::DetachContextCell;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_DetachContextCell_Arguments {
    pub the_context: V<Context>,
    pub new_value: V<Object>,
    pub i: V<WordWithBits<64>>,
}

impl builtin_DetachContextCell_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_Context(this, (*this).the_context, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_Context(
        this: *const Self,
        arg: V<Context>,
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
        Self::CollectArgumentsImpl_V_Object(this, (*this).new_value, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_Object(
        this: *const Self,
        arg: V<Object>,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(args, arg.base);
        Self::CollectArguments_IndexTag_2(this, args, false, IndexTag::<2> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn CollectArguments_IndexTag_2(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<2>,
    ) {
        Self::CollectArgumentsImpl_V_Word64(this, (*this).i, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_Word64(
        this: *const Self,
        arg: V<WordWithBits<64>>,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<2>,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(args, arg.base);
    }
}

impl builtin_DetachContextCell {
    pub const kCanTriggerLazyDeopt: bool = true;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 7 },
        consumes: EffectDimensions { bits: 77 },
        bits: 4,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_ToNumber {
    pub _empty: u8,
}

impl builtin_ToNumber {
    pub const kFunction: Builtin = builtin::ToNumber;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_ToNumber_Arguments {
    pub input: V<Object>,
}

impl builtin_ToNumber_Arguments {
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

impl builtin_ToNumber {
    pub const kCanTriggerLazyDeopt: bool = true;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_ToNumeric {
    pub _empty: u8,
}

impl builtin_ToNumeric {
    pub const kFunction: Builtin = builtin::ToNumeric;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_ToNumeric_Arguments {
    pub input: V<Object>,
}

impl builtin_ToNumeric_Arguments {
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

impl builtin_ToNumeric {
    pub const kCanTriggerLazyDeopt: bool = true;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_NonNumberToNumeric {
    pub _empty: u8,
}

impl builtin_NonNumberToNumeric {
    pub const kFunction: Builtin = builtin::NonNumberToNumeric;
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_NonNumberToNumeric_Arguments {
    pub input: V<JSAnyNotNumber>,
}

#[cfg(feature = "builtins")]
impl builtin_NonNumberToNumeric_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_JSAnyNotNumber(this, (*this).input, args, must_be_nullopt, tag);
    }
}

impl builtin_NonNumberToNumeric {
    pub const kCanTriggerLazyDeopt: bool = true;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_CopyFastSmiOrObjectElements {
    pub _empty: u8,
}

impl builtin_CopyFastSmiOrObjectElements {
    pub const kFunction: Builtin = builtin::CopyFastSmiOrObjectElements;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_CopyFastSmiOrObjectElements_Arguments {
    pub object: V<Object>,
}

impl builtin_CopyFastSmiOrObjectElements_Arguments {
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

impl builtin_CopyFastSmiOrObjectElements {
    pub const kCanTriggerLazyDeopt: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kEliminatable, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 31 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_FindOrderedHashEntry<const B: i32> {
    pub _empty: u8,
}

impl builtin_FindOrderedHashEntry<531> {
    pub const turboshaft_kFunction_9c633: Builtin = 531;
}

impl builtin_FindOrderedHashEntry<763> {
    pub const turboshaft_kFunction_e7be1: Builtin = 763;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_FindOrderedHashEntry_Arguments<const B: i32> {
    pub table: V<Object>,
    pub key: V<Object>,
}

impl<const B: i32> builtin_FindOrderedHashEntry_Arguments<B> {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl(this, (*this).table, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl(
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
        Self::CollectArgumentsImpl_IndexTag_1(this, (*this).key, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_IndexTag_1(
        this: *const Self,
        arg: V<Object>,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(args, arg.base);
    }
}

pub const turboshaft_kCanTriggerLazyDeopt_ef2d7: bool = false;

pub const turboshaft_kProperties_a4298: Flags<u8> = Flags::<u8, u8> { mask_: 96, _of: std::marker::PhantomData };

/// Looking up a string key can internalize it in place into a ThinString.
pub const turboshaft_kEffects_ab3f3: OpEffects = OpEffects {
    produces: EffectDimensions { bits: 23 },
    consumes: EffectDimensions { bits: 109 },
    bits: 7,
    unused_padding_2: 0,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_WeakMapLookupHashIndex {
    pub _empty: u8,
}

impl builtin_WeakMapLookupHashIndex {
    pub const kFunction: Builtin = builtin::WeakMapLookupHashIndex;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_WeakMapLookupHashIndex_Arguments {
    pub table: V<EphemeronHashTable>,
    pub key: V<Object>,
}

impl builtin_WeakMapLookupHashIndex_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_EphemeronHashTable(this, (*this).table, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_EphemeronHashTable(
        this: *const Self,
        arg: V<EphemeronHashTable>,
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
        Self::CollectArgumentsImpl_V_Object(this, (*this).key, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_Object(
        this: *const Self,
        arg: V<Object>,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(args, arg.base);
    }
}

impl builtin_WeakMapLookupHashIndex {
    pub const kCanTriggerLazyDeopt: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kEliminatable, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 3 },
        consumes: EffectDimensions { bits: 76 },
        bits: 0,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_GrowFastElements<const B: i32> {
    pub _empty: u8,
}

impl builtin_GrowFastElements<136> {
    pub const turboshaft_kFunction_27c58: Builtin = 136;
}

impl builtin_GrowFastElements<137> {
    pub const turboshaft_kFunction_5cfac: Builtin = 137;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_GrowFastElements_Arguments<const B: i32> {
    pub object: V<Object>,
    pub size: V<Smi>,
}

impl<const B: i32> builtin_GrowFastElements_Arguments<B> {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_Object_ref(this, (*this).object, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_Object_ref(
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
        Self::CollectArgumentsImpl(this, (*this).size, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl(
        this: *const Self,
        arg: V<Smi>,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(args, arg.base);
    }
}

pub const turboshaft_kCanTriggerLazyDeopt_9083b: bool = false;

pub const turboshaft_kProperties_65c3d: Flags<u8> =
    Flags::<u8, u8> { mask_: Operator::kEliminatable, _of: std::marker::PhantomData };

pub const turboshaft_kEffects_7de61: OpEffects = OpEffects {
    produces: EffectDimensions { bits: 31 },
    consumes: EffectDimensions { bits: 111 },
    bits: 7,
    unused_padding_2: 0,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_NewArgumentsElements<const B: i32> {
    pub _empty: u8,
}

impl builtin_NewArgumentsElements<1414> {
    pub const turboshaft_kFunction_c8e33: Builtin = 1414;
}

impl builtin_NewArgumentsElements<1412> {
    pub const turboshaft_kFunction_5e0e5: Builtin = 1412;
}

impl builtin_NewArgumentsElements<1413> {
    pub const turboshaft_kFunction_f72a7: Builtin = 1413;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_NewArgumentsElements_Arguments<const B: i32> {
    pub frame: V<WordWithBits<64>>,
    pub formal_parameter_count: V<WordWithBits<64>>,
    pub arguments_count: V<Smi>,
}

impl<const B: i32> builtin_NewArgumentsElements_Arguments<B> {
    /// TODO(nicohartmann@): First argument should be replaced by a proper
    /// RawPtr.
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        // TODO(nicohartmann@): First argument should be replaced by a proper
        // RawPtr.
        Self::turboshaft_CollectArgumentsImpl_V_Word64_ref_SmallVector_OpIndex_8_ref_bool_Ind_f8fd5(
            this,
            (*this).frame,
            args,
            must_be_nullopt,
            tag,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CollectArgumentsImpl_V_Word64_ref_SmallVector_OpIndex_8_ref_bool_Ind_f8fd5(
        this: *const Self,
        arg: V<WordWithBits<64>>,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        p3: bool,
        p4: IndexTag_0,
    ) {
        // TODO(nicohartmann@): First argument should be replaced by a proper
        // RawPtr.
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
        Self::turboshaft_CollectArgumentsImpl_V_Word64_ref_SmallVector_OpIndex_8_ref_bool_Ind_99313(
            this,
            (*this).formal_parameter_count,
            args,
            must_be_nullopt,
            tag,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CollectArgumentsImpl_V_Word64_ref_SmallVector_OpIndex_8_ref_bool_Ind_99313(
        this: *const Self,
        arg: V<WordWithBits<64>>,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(args, arg.base);
        Self::CollectArguments_IndexTag_2(this, args, false, IndexTag::<2> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn CollectArguments_IndexTag_2(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<2>,
    ) {
        Self::CollectArgumentsImpl(this, (*this).arguments_count, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl(
        this: *const Self,
        arg: V<Smi>,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<2>,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(args, arg.base);
    }
}

pub const turboshaft_kCanTriggerLazyDeopt_7fbe1: bool = false;

pub const turboshaft_kProperties_1fbf0: Flags<u8> =
    Flags::<u8, u8> { mask_: Operator::kEliminatable, _of: std::marker::PhantomData };

pub const turboshaft_kEffects_61af4: OpEffects = OpEffects {
    produces: EffectDimensions { bits: 16 },
    consumes: EffectDimensions { bits: 96 },
    bits: 3,
    unused_padding_2: 0,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_Int32ToString {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_Int32ToString_Arguments {
    pub input: V<WordWithBits<32>>,
}

impl builtin_Int32ToString_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_Word32(this, (*this).input, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_Word32(
        this: *const Self,
        arg: V<WordWithBits<32>>,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        p3: bool,
        p4: IndexTag_0,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(args, arg.base);
    }
}

impl builtin_Int32ToString {
    pub const kCanTriggerLazyDeopt: bool = false;

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };

    pub const kFunction: Builtin = builtin::Int32ToString;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kEliminatable, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_Float64ToString {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_Float64ToString_Arguments {
    pub input: V<FloatWithBits<64>>,
}

impl builtin_Float64ToString_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_Float64(this, (*this).input, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_Float64(
        this: *const Self,
        arg: V<FloatWithBits<64>>,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        p3: bool,
        p4: IndexTag_0,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(args, arg.base);
    }
}

impl builtin_Float64ToString {
    pub const kCanTriggerLazyDeopt: bool = false;

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };

    pub const kFunction: Builtin = builtin::Float64ToString;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kEliminatable, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_SmiToString {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_SmiToString_Arguments {
    pub input: V<Smi>,
}

impl builtin_SmiToString_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_Smi(this, (*this).input, args, must_be_nullopt, tag);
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

impl builtin_SmiToString {
    pub const kCanTriggerLazyDeopt: bool = false;

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };

    pub const kFunction: Builtin = builtin::SmiToString;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kEliminatable, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_NumberToString {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_NumberToString_Arguments {
    pub input: V_Number,
}

impl builtin_NumberToString_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_Number(this, (*this).input, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_Number(
        this: *const Self,
        arg: V_Number,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        p3: bool,
        p4: IndexTag_0,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(args, arg.base);
    }
}

impl builtin_NumberToString {
    pub const kCanTriggerLazyDeopt: bool = false;

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };

    pub const kFunction: Builtin = builtin::NumberToString;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kEliminatable, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_ToString {
    pub _empty: u8,
}

impl builtin_ToString {
    pub const kFunction: Builtin = builtin::ToString;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_ToString_Arguments {
    pub o: V<Object>,
}

impl builtin_ToString_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_Object(this, (*this).o, args, must_be_nullopt, tag);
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

impl builtin_ToString {
    pub const kCanTriggerLazyDeopt: bool = true;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_PlainPrimitiveToNumber {
    pub _empty: u8,
}

impl builtin_PlainPrimitiveToNumber {
    pub const kFunction: Builtin = builtin::PlainPrimitiveToNumber;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_PlainPrimitiveToNumber_Arguments {
    pub input: V<Union_Smi_HeapNumber_667a>,
}

impl builtin_PlainPrimitiveToNumber_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_ae47(this, (*this).input, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_ae47(
        this: *const Self,
        arg: V<Union_Smi_HeapNumber_667a>,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        p3: bool,
        p4: IndexTag_0,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(args, arg.base);
    }
}

impl builtin_PlainPrimitiveToNumber {
    pub const kCanTriggerLazyDeopt: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kEliminatable, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_SameValue {
    pub _empty: u8,
}

impl builtin_SameValue {
    pub const kFunction: Builtin = builtin::SameValue;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_SameValue_Arguments {
    pub left: V<Object>,
    pub right: V<Object>,
}

impl builtin_SameValue_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_Object(this, (*this).left, args, must_be_nullopt, tag);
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
        Self::CollectArgumentsImpl_V_Object_IndexTag_1(this, (*this).right, args, must_be_nullopt, tag);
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

impl builtin_SameValue {
    pub const kCanTriggerLazyDeopt: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kEliminatable, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 3,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_SameValueNumbersOnly {
    pub _empty: u8,
}

impl builtin_SameValueNumbersOnly {
    pub const kFunction: Builtin = builtin::SameValueNumbersOnly;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_SameValueNumbersOnly_Arguments {
    pub left: V<Object>,
    pub right: V<Object>,
}

impl builtin_SameValueNumbersOnly_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_Object(this, (*this).left, args, must_be_nullopt, tag);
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
        Self::CollectArgumentsImpl_V_Object_IndexTag_1(this, (*this).right, args, must_be_nullopt, tag);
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

impl builtin_SameValueNumbersOnly {
    pub const kCanTriggerLazyDeopt: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kEliminatable, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 3 },
        consumes: EffectDimensions { bits: 76 },
        bits: 0,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_StringAdd_NoMapCheck {
    pub _empty: u8,
}

impl builtin_StringAdd_NoMapCheck {
    pub const kFunction: Builtin = builtin::StringAdd_NoMapCheck;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_StringAdd_NoMapCheck_Arguments {
    pub left: V<String_>,
    pub right: V<String_>,
}

impl builtin_StringAdd_NoMapCheck_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_String_(this, (*this).left, args, must_be_nullopt, tag);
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
        Self::CollectArgumentsImpl_V_String__IndexTag_1(this, (*this).right, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_String__IndexTag_1(
        this: *const Self,
        arg: V<String_>,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(args, arg.base);
    }
}

impl builtin_StringAdd_NoMapCheck {
    pub const kCanTriggerLazyDeopt: bool = false;

    pub const kProperties: Flags<u8> = Flags::<u8, u8> { mask_: 80, _of: std::marker::PhantomData };

    /// This will only write in a fresh object, so the writes are not visible
    /// from Turboshaft, and CanAllocate is enough.
    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_StringEqual {
    pub _empty: u8,
}

impl builtin_StringEqual {
    pub const kFunction: Builtin = builtin::StringEqual;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_StringEqual_Arguments {
    pub left: V<String_>,
    pub right: V<String_>,
    pub length: V<WordWithBits<64>>,
}

impl builtin_StringEqual_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_String_(this, (*this).left, args, must_be_nullopt, tag);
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
        Self::CollectArgumentsImpl_V_String__IndexTag_1(this, (*this).right, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_String__IndexTag_1(
        this: *const Self,
        arg: V<String_>,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(args, arg.base);
        Self::CollectArguments_IndexTag_2(this, args, false, IndexTag::<2> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn CollectArguments_IndexTag_2(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<2>,
    ) {
        Self::CollectArgumentsImpl_V_Word64(this, (*this).length, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_Word64(
        this: *const Self,
        arg: V<WordWithBits<64>>,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<2>,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(args, arg.base);
    }
}

impl builtin_StringEqual {
    pub const kCanTriggerLazyDeopt: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kEliminatable, _of: std::marker::PhantomData };

    /// If the strings aren't flat, StringEqual could flatten them, which will
    /// allocate new strings.
    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_StringFromCodePointAt {
    pub _empty: u8,
}

impl builtin_StringFromCodePointAt {
    pub const kFunction: Builtin = builtin::StringFromCodePointAt;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_StringFromCodePointAt_Arguments {
    pub receiver: V<String_>,
    pub position: V<WordWithBits<64>>,
}

impl builtin_StringFromCodePointAt_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_String_(this, (*this).receiver, args, must_be_nullopt, tag);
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
        Self::CollectArgumentsImpl_V_Word64(this, (*this).position, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_Word64(
        this: *const Self,
        arg: V<WordWithBits<64>>,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(args, arg.base);
    }
}

impl builtin_StringFromCodePointAt {
    pub const kCanTriggerLazyDeopt: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kEliminatable, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_StringIndexOf {
    pub _empty: u8,
}

impl builtin_StringIndexOf {
    pub const kFunction: Builtin = builtin::StringIndexOf;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_StringIndexOf_Arguments {
    pub s: V<String_>,
    pub search_string: V<String_>,
    pub start: V<Smi>,
}

impl builtin_StringIndexOf_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_String_(this, (*this).s, args, must_be_nullopt, tag);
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
        Self::CollectArgumentsImpl_V_String__IndexTag_1(this, (*this).search_string, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_String__IndexTag_1(
        this: *const Self,
        arg: V<String_>,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(args, arg.base);
        Self::CollectArguments_IndexTag_2(this, args, false, IndexTag::<2> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn CollectArguments_IndexTag_2(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<2>,
    ) {
        Self::CollectArgumentsImpl_V_Smi(this, (*this).start, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_Smi(
        this: *const Self,
        arg: V<Smi>,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<2>,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(args, arg.base);
    }
}

impl builtin_StringIndexOf {
    pub const kCanTriggerLazyDeopt: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kEliminatable, _of: std::marker::PhantomData };

    /// StringIndexOf does a ToString on the receiver, which can allocate a new
    /// string.
    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_StringComparison<const B: i32> {
    pub _empty: u8,
}

impl builtin_StringComparison<78> {
    pub const turboshaft_kFunction_c8596: Builtin = 78;
}

impl builtin_StringComparison<79> {
    pub const turboshaft_kFunction_eeead: Builtin = 79;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_StringComparison_Arguments<const B: i32> {
    pub left: V<String_>,
    pub right: V<String_>,
}

impl<const B: i32> builtin_StringComparison_Arguments<B> {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl(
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
        Self::CollectArgumentsImpl_IndexTag_1(this, (*this).right, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_IndexTag_1(
        this: *const Self,
        arg: V<String_>,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(args, arg.base);
    }
}

pub const turboshaft_kCanTriggerLazyDeopt_b84e7: bool = false;

pub const turboshaft_kProperties_aef9a: Flags<u8> =
    Flags::<u8, u8> { mask_: Operator::kEliminatable, _of: std::marker::PhantomData };

pub const turboshaft_kEffects_71cd5: OpEffects = OpEffects {
    produces: EffectDimensions { bits: 19 },
    consumes: EffectDimensions { bits: 108 },
    bits: 2,
    unused_padding_2: 0,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_StringSubstring {
    pub _empty: u8,
}

impl builtin_StringSubstring {
    pub const kFunction: Builtin = builtin::StringSubstring;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_StringSubstring_Arguments {
    pub string: V<String_>,
    pub from: V<WordWithBits<64>>,
    pub to: V<WordWithBits<64>>,
}

impl builtin_StringSubstring_Arguments {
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
        Self::CollectArgumentsImpl_V_Word64(this, (*this).from, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_Word64(
        this: *const Self,
        arg: V<WordWithBits<64>>,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(args, arg.base);
        Self::CollectArguments_IndexTag_2(this, args, false, IndexTag::<2> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn CollectArguments_IndexTag_2(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<2>,
    ) {
        Self::CollectArgumentsImpl_V_Word64_IndexTag_2(this, (*this).to, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_Word64_IndexTag_2(
        this: *const Self,
        arg: V<WordWithBits<64>>,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<2>,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(args, arg.base);
    }
}

impl builtin_StringSubstring {
    pub const kCanTriggerLazyDeopt: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kEliminatable, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_StringToLowerCaseIntl {
    pub _empty: u8,
}

impl builtin_StringToLowerCaseIntl {
    pub const kFunction: Builtin = builtin::StringToLowerCaseIntl;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_StringToLowerCaseIntl_Arguments {
    pub string: V<String_>,
}

impl builtin_StringToLowerCaseIntl_Arguments {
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

impl builtin_StringToLowerCaseIntl {
    pub const kCanTriggerLazyDeopt: bool = true;

    pub const kProperties: Flags<u8> = Flags::<u8, u8> { mask_: 28, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_StringFastLocaleCompare {
    pub _empty: u8,
}

impl builtin_StringFastLocaleCompare {
    pub const kFunction: Builtin = builtin::StringFastLocaleCompare;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_StringFastLocaleCompare_Arguments {
    pub locale_compare_fn: V<JSFunction>,
    pub left: V<Object>,
    pub right: V<Object>,
    pub locales: V_Union_String__Undefined,
}

impl builtin_StringFastLocaleCompare_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_JSFunction(this, (*this).locale_compare_fn, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_JSFunction(
        this: *const Self,
        arg: V<JSFunction>,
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
        Self::CollectArgumentsImpl_V_Object(this, (*this).left, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_Object(
        this: *const Self,
        arg: V<Object>,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(args, arg.base);
        Self::CollectArguments_IndexTag_2(this, args, false, IndexTag::<2> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn CollectArguments_IndexTag_2(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<2>,
    ) {
        Self::CollectArgumentsImpl_V_Object_IndexTag_2(this, (*this).right, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_Object_IndexTag_2(
        this: *const Self,
        arg: V<Object>,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<2>,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(args, arg.base);
        Self::CollectArguments_IndexTag_3(this, args, false, IndexTag::<3> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn CollectArguments_IndexTag_3(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<3>,
    ) {
        Self::CollectArgumentsImpl_V_Union_String__Undefined(this, (*this).locales, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_Union_String__Undefined(
        this: *const Self,
        arg: V_Union_String__Undefined,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<3>,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(args, arg.base);
    }
}

impl builtin_StringFastLocaleCompare {
    pub const kCanTriggerLazyDeopt: bool = true;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };

    /// The bailout calls back into JS via String.prototype.localeCompare, so
    /// worst-case effects.
    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_StringToNumber {
    pub _empty: u8,
}

impl builtin_StringToNumber {
    pub const kFunction: Builtin = builtin::StringToNumber;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_StringToNumber_Arguments {
    pub input: V<String_>,
}

impl builtin_StringToNumber_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_String_(this, (*this).input, args, must_be_nullopt, tag);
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

impl builtin_StringToNumber {
    pub const kCanTriggerLazyDeopt: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kEliminatable, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_ToBoolean {
    pub _empty: u8,
}

impl builtin_ToBoolean {
    pub const kFunction: Builtin = builtin::ToBoolean;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_ToBoolean_Arguments {
    pub input: V<Object>,
}

impl builtin_ToBoolean_Arguments {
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

impl builtin_ToBoolean {
    pub const kCanTriggerLazyDeopt: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kEliminatable, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 3 },
        consumes: EffectDimensions { bits: 76 },
        bits: 0,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_ToObject {
    pub _empty: u8,
}

impl builtin_ToObject {
    pub const kFunction: Builtin = builtin::ToObject;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_ToObject_Arguments {
    pub input: V<Object>,
}

impl builtin_ToObject_Arguments {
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

impl builtin_ToObject {
    pub const kCanTriggerLazyDeopt: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kEliminatable, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 3,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_CreateFunctionContext<const B: i32> {
    pub _empty: u8,
}

impl builtin_CreateFunctionContext<1066> {
    pub const turboshaft_kFunction_5fb6c: Builtin = 1066;
}

impl builtin_CreateFunctionContext<1067> {
    pub const turboshaft_kFunction_e591a: Builtin = 1067;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_CreateFunctionContext_Arguments<const B: i32> {
    pub scope_info: V<ScopeInfo>,
    pub slots: V<WordWithBits<32>>,
}

impl<const B: i32> builtin_CreateFunctionContext_Arguments<B> {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_ScopeInfo_ref(this, (*this).scope_info, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_ScopeInfo_ref(
        this: *const Self,
        arg: V<ScopeInfo>,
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
        Self::CollectArgumentsImpl(this, (*this).slots, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl(
        this: *const Self,
        arg: V<WordWithBits<32>>,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(args, arg.base);
    }
}

pub const turboshaft_kCanTriggerLazyDeopt_62c02: bool = true;

pub const turboshaft_kProperties_81d2a: Flags<u8> =
    Flags::<u8, u8> { mask_: Operator::kEliminatable, _of: std::marker::PhantomData };

pub const turboshaft_kEffects_fcf8c: OpEffects = OpEffects {
    produces: EffectDimensions { bits: 19 },
    consumes: EffectDimensions { bits: 108 },
    bits: 3,
    unused_padding_2: 0,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_FastNewClosure {
    pub _empty: u8,
}

impl builtin_FastNewClosure {
    pub const kFunction: Builtin = builtin::FastNewClosure;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_FastNewClosure_Arguments {
    pub shared_function_info: V<SharedFunctionInfo>,
    pub feedback_cell: V<FeedbackCell>,
}

impl builtin_FastNewClosure_Arguments {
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

impl builtin_FastNewClosure {
    pub const kCanTriggerLazyDeopt: bool = true;

    pub const kProperties: Flags<u8> = Flags::<u8, u8> { mask_: 112, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 31 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_Typeof {
    pub _empty: u8,
}

impl builtin_Typeof {
    pub const kFunction: Builtin = builtin::Typeof;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_Typeof_Arguments {
    pub object: V<Object>,
}

impl builtin_Typeof_Arguments {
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

impl builtin_Typeof {
    pub const kCanTriggerLazyDeopt: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kEliminatable, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 3 },
        consumes: EffectDimensions { bits: 76 },
        bits: 0,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_WasmTypeAssertionFailed {
    pub _empty: u8,
}

impl builtin_WasmTypeAssertionFailed {
    pub const kFunction: Builtin = builtin::WasmTypeAssertionFailed;

    pub const kCanTriggerLazyDeopt: bool = false;

    pub const kProperties: Flags<u8> = Flags::<u8, u8> { mask_: 96, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 0 },
        consumes: EffectDimensions { bits: 64 },
        bits: 4,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_WasmRefFunc {
    pub _empty: u8,
}

impl builtin_WasmRefFunc {
    pub const kFunction: Builtin = builtin::WasmRefFunc;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_WasmRefFunc_Arguments {
    pub wasm_instance: V<WasmTrustedInstanceData>,
    pub function_index: V<WordWithBits<32>>,
}

impl builtin_WasmRefFunc_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_WasmTrustedInstanceData(this, (*this).wasm_instance, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_WasmTrustedInstanceData(
        this: *const Self,
        arg: V<WasmTrustedInstanceData>,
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
        Self::CollectArgumentsImpl_V_Word32(this, (*this).function_index, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_Word32(
        this: *const Self,
        arg: V<WordWithBits<32>>,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(args, arg.base);
    }
}

impl builtin_WasmRefFunc {
    pub const kCanTriggerLazyDeopt: bool = false;

    pub const kProperties: Flags<u8> = Flags::<u8, u8> { mask_: Operator::kNoThrow, _of: std::marker::PhantomData };

    /// TODO(nicohartmann@): Use more precise effects.
    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_LoadIC {
    pub _empty: u8,
}

impl builtin_LoadIC {
    pub const kFunction: Builtin = builtin::LoadIC;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_LoadIC_Arguments {
    pub object: V<Object>,
    pub name: V<Name>,
    pub slot: V<Object>,
    pub vector: V<HeapObject>,
}

impl builtin_LoadIC_Arguments {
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
        Self::CollectArgumentsImpl_V_Name(this, (*this).name, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_Name(
        this: *const Self,
        arg: V<Name>,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<1>,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(args, arg.base);
        Self::CollectArguments_IndexTag_2(this, args, false, IndexTag::<2> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn CollectArguments_IndexTag_2(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<2>,
    ) {
        Self::CollectArgumentsImpl_V_Object_IndexTag_2(this, (*this).slot, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_Object_IndexTag_2(
        this: *const Self,
        arg: V<Object>,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<2>,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(args, arg.base);
        Self::CollectArguments_IndexTag_3(this, args, false, IndexTag::<3> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn CollectArguments_IndexTag_3(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<3>,
    ) {
        Self::CollectArgumentsImpl_V_HeapObject(this, (*this).vector, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_HeapObject(
        this: *const Self,
        arg: V<HeapObject>,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<3>,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(args, arg.base);
    }
}

impl builtin_LoadIC {
    pub const kCanTriggerLazyDeopt: bool = true;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_LoadSuperIC {
    pub _empty: u8,
}

impl builtin_LoadSuperIC {
    pub const kFunction: Builtin = builtin::LoadSuperIC;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct builtin_LoadSuperIC_Arguments {
    pub receiver: V<Object>,
    pub lookup_start_object: V<Object>,
    pub name: V<Name>,
    pub slot: V<Object>,
    pub vector: V<HeapObject>,
}

impl builtin_LoadSuperIC_Arguments {
    #[inline]
    pub unsafe fn CollectArguments(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag_0,
    ) {
        Self::CollectArgumentsImpl_V_Object(this, (*this).receiver, args, must_be_nullopt, tag);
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
        Self::CollectArgumentsImpl_V_Object_IndexTag_1(this, (*this).lookup_start_object, args, must_be_nullopt, tag);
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
        Self::CollectArguments_IndexTag_2(this, args, false, IndexTag::<2> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn CollectArguments_IndexTag_2(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<2>,
    ) {
        Self::CollectArgumentsImpl_V_Name(this, (*this).name, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_Name(
        this: *const Self,
        arg: V<Name>,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<2>,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(args, arg.base);
        Self::CollectArguments_IndexTag_3(this, args, false, IndexTag::<3> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn CollectArguments_IndexTag_3(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<3>,
    ) {
        Self::CollectArgumentsImpl_V_Object_IndexTag_3(this, (*this).slot, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_Object_IndexTag_3(
        this: *const Self,
        arg: V<Object>,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<3>,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(args, arg.base);
        Self::CollectArguments_IndexTag_4(this, args, false, IndexTag::<4> { _empty: 0 });
    }

    #[inline]
    pub unsafe fn CollectArguments_IndexTag_4(
        this: *const Self,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        must_be_nullopt: bool,
        tag: IndexTag<4>,
    ) {
        Self::CollectArgumentsImpl_V_HeapObject(this, (*this).vector, args, must_be_nullopt, tag);
    }

    #[inline]
    pub unsafe fn CollectArgumentsImpl_V_HeapObject(
        this: *const Self,
        arg: V<HeapObject>,
        args: *mut base_SmallVector_fb147<OpIndex, 8>,
        p3: bool,
        p4: IndexTag<4>,
    ) {
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(args, arg.base);
    }
}

impl builtin_LoadSuperIC {
    pub const kCanTriggerLazyDeopt: bool = true;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_Descriptor<Derived> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Derived>,
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_ThrowDataViewDetachedError> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_064cd(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor =
            Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_ThrowDataViewDetachedError::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_ThrowDataViewDetachedError::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_ThrowDataViewDetachedError::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(BuiltinCallDescriptor_ThrowDataViewDetachedError::kProperties, Operator::kNoThrow)
                .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_ThrowDataViewOutOfBounds> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_d1c90(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor =
            Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_ThrowDataViewOutOfBounds::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_ThrowDataViewOutOfBounds::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_ThrowDataViewOutOfBounds::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(BuiltinCallDescriptor_ThrowDataViewOutOfBounds::kProperties, Operator::kNoThrow)
                .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_ThrowDataViewTypeError> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_8ac37(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor =
            Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_ThrowDataViewTypeError::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_ThrowDataViewTypeError::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_ThrowDataViewTypeError::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(BuiltinCallDescriptor_ThrowDataViewTypeError::kProperties, Operator::kNoThrow)
                .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_ThrowIndexOfCalledOnNull> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_01c15(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor =
            Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_ThrowIndexOfCalledOnNull::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_ThrowIndexOfCalledOnNull::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_ThrowIndexOfCalledOnNull::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(BuiltinCallDescriptor_ThrowIndexOfCalledOnNull::kProperties, Operator::kNoThrow)
                .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_ThrowToLowerCaseCalledOnNull> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_6f4da(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor =
            Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_ThrowToLowerCaseCalledOnNull::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_ThrowToLowerCaseCalledOnNull::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_ThrowToLowerCaseCalledOnNull::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(BuiltinCallDescriptor_ThrowToLowerCaseCalledOnNull::kProperties, Operator::kNoThrow)
                .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmAllocateDescriptorStruct> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_8ca56(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor =
            Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmAllocateDescriptorStruct::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmAllocateDescriptorStruct::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmAllocateDescriptorStruct::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmAllocateDescriptorStruct::kProperties, Operator::kNoThrow)
                .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmAllocateFixedArray> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_e92b7(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor =
            Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmAllocateFixedArray::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmAllocateFixedArray::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmAllocateFixedArray::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmAllocateFixedArray::kProperties, Operator::kNoThrow)
                .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmArrayInitSegment> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_1b533(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor =
            Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmArrayInitSegment::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmArrayInitSegment::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmArrayInitSegment::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmArrayInitSegment::kProperties, Operator::kNoThrow)
                .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmArrayNewSegment> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_d3007(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor =
            Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmArrayNewSegment::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmArrayNewSegment::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmArrayNewSegment::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmArrayNewSegment::kProperties, Operator::kNoThrow)
                .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmFXResume> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_72f40(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmFXResume::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmFXResume::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmFXResume::kProperties,
            call_mode,
        );
        let can_throw = base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmFXResume::kProperties, Operator::kNoThrow)
            .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmFXResumeThrow> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_057f2(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor =
            Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmFXResumeThrow::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmFXResumeThrow::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmFXResumeThrow::kProperties,
            call_mode,
        );
        let can_throw = base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmFXResumeThrow::kProperties, Operator::kNoThrow)
            .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmFXResumeThrowRef> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_0a781(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor =
            Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmFXResumeThrowRef::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmFXResumeThrowRef::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmFXResumeThrowRef::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmFXResumeThrowRef::kProperties, Operator::kNoThrow)
                .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmFXSuspend> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_bd2ea(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmFXSuspend::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmFXSuspend::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmFXSuspend::kProperties,
            call_mode,
        );
        let can_throw = base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmFXSuspend::kProperties, Operator::kNoThrow)
            .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmFXSwitch> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_34123(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmFXSwitch::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmFXSwitch::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmFXSwitch::kProperties,
            call_mode,
        );
        let can_throw = base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmFXSwitch::kProperties, Operator::kNoThrow)
            .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmFastApiCallTypeCheckAndUpdateIC> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_3d8b7(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor =
            Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmFastApiCallTypeCheckAndUpdateIC::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmFastApiCallTypeCheckAndUpdateIC::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmFastApiCallTypeCheckAndUpdateIC::kProperties,
            call_mode,
        );
        let can_throw = base_op_and_T_T_da37f(
            BuiltinCallDescriptor_WasmFastApiCallTypeCheckAndUpdateIC::kProperties,
            Operator::kNoThrow,
        )
        .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmFloat64ToString> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_1929e(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor =
            Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmFloat64ToString::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmFloat64ToString::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmFloat64ToString::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmFloat64ToString::kProperties, Operator::kNoThrow)
                .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmFunctionTableGet> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_c0ec8(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor =
            Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmFunctionTableGet::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmFunctionTableGet::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmFunctionTableGet::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmFunctionTableGet::kProperties, Operator::kNoThrow)
                .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmGetOwnProperty> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_01191(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor =
            Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmGetOwnProperty::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmGetOwnProperty::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmGetOwnProperty::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmGetOwnProperty::kProperties, Operator::kNoThrow)
                .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmI32AtomicWait> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_b443a(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor =
            Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmI32AtomicWait::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmI32AtomicWait::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmI32AtomicWait::kProperties,
            call_mode,
        );
        let can_throw = base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmI32AtomicWait::kProperties, Operator::kNoThrow)
            .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmI64AtomicWait> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_0b878(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor =
            Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmI64AtomicWait::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmI64AtomicWait::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmI64AtomicWait::kProperties,
            call_mode,
        );
        let can_throw = base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmI64AtomicWait::kProperties, Operator::kNoThrow)
            .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmIntToString> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_58786(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor =
            Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmIntToString::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmIntToString::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmIntToString::kProperties,
            call_mode,
        );
        let can_throw = base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmIntToString::kProperties, Operator::kNoThrow)
            .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmJSStringEqual> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_6d18a(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor =
            Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmJSStringEqual::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmJSStringEqual::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmJSStringEqual::kProperties,
            call_mode,
        );
        let can_throw = base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmJSStringEqual::kProperties, Operator::kNoThrow)
            .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmManagedObjectWait32> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_af6ba(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor =
            Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmManagedObjectWait32::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmManagedObjectWait32::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmManagedObjectWait32::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmManagedObjectWait32::kProperties, Operator::kNoThrow)
                .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmManagedObjectWait64> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_0f258(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor =
            Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmManagedObjectWait64::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmManagedObjectWait64::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmManagedObjectWait64::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmManagedObjectWait64::kProperties, Operator::kNoThrow)
                .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmManagedObjectWaitRef> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_e30a4(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor =
            Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmManagedObjectWaitRef::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmManagedObjectWaitRef::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmManagedObjectWaitRef::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmManagedObjectWaitRef::kProperties, Operator::kNoThrow)
                .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmMemoryGrow> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_0dd1c(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor =
            Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmMemoryGrow::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmMemoryGrow::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmMemoryGrow::kProperties,
            call_mode,
        );
        let can_throw = base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmMemoryGrow::kProperties, Operator::kNoThrow)
            .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmPropagateException> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_36dc0(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor =
            Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmPropagateException::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmPropagateException::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmPropagateException::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmPropagateException::kProperties, Operator::kNoThrow)
                .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmRethrow> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_7449d(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmRethrow::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmRethrow::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmRethrow::kProperties,
            call_mode,
        );
        let can_throw = base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmRethrow::kProperties, Operator::kNoThrow)
            .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmStringAdd_NoMapCheck> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_dc209(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor =
            Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmStringAdd_NoMapCheck::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmStringAdd_NoMapCheck::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmStringAdd_NoMapCheck::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmStringAdd_NoMapCheck::kProperties, Operator::kNoThrow)
                .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmStringAdd_NoMapCheck_Shared> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_cab77(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor =
            Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmStringAdd_NoMapCheck_Shared::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmStringAdd_NoMapCheck_Shared::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmStringAdd_NoMapCheck_Shared::kProperties,
            call_mode,
        );
        let can_throw = base_op_and_T_T_da37f(
            BuiltinCallDescriptor_WasmStringAdd_NoMapCheck_Shared::kProperties,
            Operator::kNoThrow,
        )
        .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmStringAsIter> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_e101a(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor =
            Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmStringAsIter::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmStringAsIter::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmStringAsIter::kProperties,
            call_mode,
        );
        let can_throw = base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmStringAsIter::kProperties, Operator::kNoThrow)
            .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmStringAsWtf16> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_c961e(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor =
            Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmStringAsWtf16::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmStringAsWtf16::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmStringAsWtf16::kProperties,
            call_mode,
        );
        let can_throw = base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmStringAsWtf16::kProperties, Operator::kNoThrow)
            .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmStringAsWtf8> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_4323e(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor =
            Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmStringAsWtf8::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmStringAsWtf8::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmStringAsWtf8::kProperties,
            call_mode,
        );
        let can_throw = base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmStringAsWtf8::kProperties, Operator::kNoThrow)
            .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmStringCodePointAt> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_83b51(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor =
            Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmStringCodePointAt::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmStringCodePointAt::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmStringCodePointAt::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmStringCodePointAt::kProperties, Operator::kNoThrow)
                .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmStringCompare> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_b96a6(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor =
            Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmStringCompare::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmStringCompare::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmStringCompare::kProperties,
            call_mode,
        );
        let can_throw = base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmStringCompare::kProperties, Operator::kNoThrow)
            .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmStringConst> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_fc23e(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor =
            Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmStringConst::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmStringConst::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmStringConst::kProperties,
            call_mode,
        );
        let can_throw = base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmStringConst::kProperties, Operator::kNoThrow)
            .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmStringEncodeWtf16> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_3d4ec(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor =
            Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmStringEncodeWtf16::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmStringEncodeWtf16::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmStringEncodeWtf16::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmStringEncodeWtf16::kProperties, Operator::kNoThrow)
                .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmStringEncodeWtf16Array> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_043f0(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor =
            Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmStringEncodeWtf16Array::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmStringEncodeWtf16Array::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmStringEncodeWtf16Array::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmStringEncodeWtf16Array::kProperties, Operator::kNoThrow)
                .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmStringEncodeWtf8> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_995ae(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor =
            Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmStringEncodeWtf8::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmStringEncodeWtf8::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmStringEncodeWtf8::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmStringEncodeWtf8::kProperties, Operator::kNoThrow)
                .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmStringEncodeWtf8Array> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_10781(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor =
            Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmStringEncodeWtf8Array::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmStringEncodeWtf8Array::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmStringEncodeWtf8Array::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmStringEncodeWtf8Array::kProperties, Operator::kNoThrow)
                .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmStringFromCodePoint> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_19214(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor =
            Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmStringFromCodePoint::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmStringFromCodePoint::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmStringFromCodePoint::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmStringFromCodePoint::kProperties, Operator::kNoThrow)
                .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmStringFromDataSegment> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_b6113(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor =
            Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmStringFromDataSegment::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmStringFromDataSegment::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmStringFromDataSegment::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmStringFromDataSegment::kProperties, Operator::kNoThrow)
                .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmStringHash> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_d0de8(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor =
            Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmStringHash::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmStringHash::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmStringHash::kProperties,
            call_mode,
        );
        let can_throw = base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmStringHash::kProperties, Operator::kNoThrow)
            .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmStringIndexOf> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_ba25c(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor =
            Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmStringIndexOf::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmStringIndexOf::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmStringIndexOf::kProperties,
            call_mode,
        );
        let can_throw = base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmStringIndexOf::kProperties, Operator::kNoThrow)
            .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmStringIsUSVSequence> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_3414c(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor =
            Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmStringIsUSVSequence::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmStringIsUSVSequence::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmStringIsUSVSequence::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmStringIsUSVSequence::kProperties, Operator::kNoThrow)
                .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmStringMeasureUtf8> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_f38a2(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor =
            Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmStringMeasureUtf8::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmStringMeasureUtf8::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmStringMeasureUtf8::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmStringMeasureUtf8::kProperties, Operator::kNoThrow)
                .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmStringMeasureWtf8> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_ad28d(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor =
            Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmStringMeasureWtf8::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmStringMeasureWtf8::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmStringMeasureWtf8::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmStringMeasureWtf8::kProperties, Operator::kNoThrow)
                .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmStringNewWtf16> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_5a846(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor =
            Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmStringNewWtf16::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmStringNewWtf16::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmStringNewWtf16::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmStringNewWtf16::kProperties, Operator::kNoThrow)
                .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmStringNewWtf16Array> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_c51ab(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor =
            Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmStringNewWtf16Array::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmStringNewWtf16Array::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmStringNewWtf16Array::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmStringNewWtf16Array::kProperties, Operator::kNoThrow)
                .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmStringNewWtf8> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_ec5c0(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor =
            Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmStringNewWtf8::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmStringNewWtf8::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmStringNewWtf8::kProperties,
            call_mode,
        );
        let can_throw = base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmStringNewWtf8::kProperties, Operator::kNoThrow)
            .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmStringNewWtf8Array> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_769b9(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor =
            Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmStringNewWtf8Array::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmStringNewWtf8Array::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmStringNewWtf8Array::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmStringNewWtf8Array::kProperties, Operator::kNoThrow)
                .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmStringSliceShared> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_1a968(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor =
            Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmStringSliceShared::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmStringSliceShared::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmStringSliceShared::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmStringSliceShared::kProperties, Operator::kNoThrow)
                .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmStringToDouble> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_19dae(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor =
            Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmStringToDouble::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmStringToDouble::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmStringToDouble::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmStringToDouble::kProperties, Operator::kNoThrow)
                .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmStringToLowerCaseIntl> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_e5884(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor =
            Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmStringToLowerCaseIntl::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmStringToLowerCaseIntl::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmStringToLowerCaseIntl::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmStringToLowerCaseIntl::kProperties, Operator::kNoThrow)
                .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmStringToUtf8Array> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_eb0e6(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor =
            Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmStringToUtf8Array::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmStringToUtf8Array::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmStringToUtf8Array::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmStringToUtf8Array::kProperties, Operator::kNoThrow)
                .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmStringViewIterAdvance> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_a9dd9(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor =
            Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmStringViewIterAdvance::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmStringViewIterAdvance::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmStringViewIterAdvance::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmStringViewIterAdvance::kProperties, Operator::kNoThrow)
                .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmStringViewIterNext> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_3cf76(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor =
            Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmStringViewIterNext::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmStringViewIterNext::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmStringViewIterNext::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmStringViewIterNext::kProperties, Operator::kNoThrow)
                .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmStringViewIterRewind> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_f13b5(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor =
            Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmStringViewIterRewind::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmStringViewIterRewind::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmStringViewIterRewind::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmStringViewIterRewind::kProperties, Operator::kNoThrow)
                .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmStringViewIterSlice> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_f999a(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor =
            Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmStringViewIterSlice::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmStringViewIterSlice::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmStringViewIterSlice::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmStringViewIterSlice::kProperties, Operator::kNoThrow)
                .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmStringViewWtf16Encode> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_6426a(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor =
            Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmStringViewWtf16Encode::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmStringViewWtf16Encode::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmStringViewWtf16Encode::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmStringViewWtf16Encode::kProperties, Operator::kNoThrow)
                .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmStringViewWtf16GetCodeUnit> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_335ff(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor =
            Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmStringViewWtf16GetCodeUnit::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmStringViewWtf16GetCodeUnit::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmStringViewWtf16GetCodeUnit::kProperties,
            call_mode,
        );
        let can_throw = base_op_and_T_T_da37f(
            BuiltinCallDescriptor_WasmStringViewWtf16GetCodeUnit::kProperties,
            Operator::kNoThrow,
        )
        .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmStringViewWtf16Slice> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_2a1a7(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor =
            Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmStringViewWtf16Slice::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmStringViewWtf16Slice::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmStringViewWtf16Slice::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmStringViewWtf16Slice::kProperties, Operator::kNoThrow)
                .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmStringViewWtf8Advance> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_95711(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor =
            Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmStringViewWtf8Advance::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmStringViewWtf8Advance::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmStringViewWtf8Advance::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmStringViewWtf8Advance::kProperties, Operator::kNoThrow)
                .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmStringViewWtf8Encode> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_261e2(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor =
            Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmStringViewWtf8Encode::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmStringViewWtf8Encode::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmStringViewWtf8Encode::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmStringViewWtf8Encode::kProperties, Operator::kNoThrow)
                .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmStringViewWtf8Slice> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_603a2(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor =
            Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmStringViewWtf8Slice::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmStringViewWtf8Slice::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmStringViewWtf8Slice::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmStringViewWtf8Slice::kProperties, Operator::kNoThrow)
                .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmTableCopy> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_4a146(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmTableCopy::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmTableCopy::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmTableCopy::kProperties,
            call_mode,
        );
        let can_throw = base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmTableCopy::kProperties, Operator::kNoThrow)
            .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmTableFill> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_f069e(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmTableFill::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmTableFill::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmTableFill::kProperties,
            call_mode,
        );
        let can_throw = base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmTableFill::kProperties, Operator::kNoThrow)
            .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmTableGrow> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_c265a(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmTableGrow::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmTableGrow::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmTableGrow::kProperties,
            call_mode,
        );
        let can_throw = base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmTableGrow::kProperties, Operator::kNoThrow)
            .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmTableInit> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_9e026(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmTableInit::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmTableInit::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmTableInit::kProperties,
            call_mode,
        );
        let can_throw = base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmTableInit::kProperties, Operator::kNoThrow)
            .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmTableSet> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_57d89(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmTableSet::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmTableSet::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmTableSet::kProperties,
            call_mode,
        );
        let can_throw = base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmTableSet::kProperties, Operator::kNoThrow)
            .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmTableSetFuncRef> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_382f6(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor =
            Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmTableSetFuncRef::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmTableSetFuncRef::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmTableSetFuncRef::kProperties,
            call_mode,
        );
        let can_throw =
            base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmTableSetFuncRef::kProperties, Operator::kNoThrow)
                .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmThrow> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_d9466(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmThrow::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmThrow::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmThrow::kProperties,
            call_mode,
        );
        let can_throw = base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmThrow::kProperties, Operator::kNoThrow)
            .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmThrowRef> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_ceb9c(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmThrowRef::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmThrowRef::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmThrowRef::kProperties,
            call_mode,
        );
        let can_throw = base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmThrowRef::kProperties, Operator::kNoThrow)
            .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

impl BuiltinCallDescriptor_Descriptor<BuiltinCallDescriptor_WasmWaitqueueNew> {
    #[inline]
    pub unsafe fn deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_81cdc(
        call_mode: StubCallMode,
        zone: *mut Zone,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        compiling_builtins: bool,
    ) -> *const TSCallDescriptor {
        let interface_descriptor =
            Builtins::CallInterfaceDescriptorFor(BuiltinCallDescriptor_WasmWaitqueueNew::kFunction);
        let descriptor = Linkage::GetStubCallDescriptor(
            zone,
            &raw const interface_descriptor,
            interface_descriptor.GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(
                if BuiltinCallDescriptor_WasmWaitqueueNew::kNeedsFrameState && !compiling_builtins {
                    CallDescriptor::kNeedsFrameState
                } else {
                    CallDescriptor::kNoFlags
                },
            ),
            BuiltinCallDescriptor_WasmWaitqueueNew::kProperties,
            call_mode,
        );
        let can_throw = base_op_and_T_T_da37f(BuiltinCallDescriptor_WasmWaitqueueNew::kProperties, Operator::kNoThrow)
            .base_op_lnot_const_f94f3();
        TSCallDescriptor::Create(
            descriptor,
            if can_throw {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            },
            lazy_deopt_on_throw,
            zone,
            std::ptr::null::<JSWasmCallParameters>(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmStringAdd_NoMapCheck {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmStringAdd_NoMapCheck {
    pub const kFunction: Builtin = builtin::WasmStringAdd_NoMapCheck;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> = Flags::<u8, u8> { mask_: 80, _of: std::marker::PhantomData };

    /// This will only write in a fresh object, so the writes are not visible
    /// from Turboshaft, and CanAllocate is enough.
    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmStringAdd_NoMapCheck_Shared {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmStringAdd_NoMapCheck_Shared {
    pub const kFunction: Builtin = builtin::WasmStringAdd_NoMapCheck_Shared;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> = Flags::<u8, u8> { mask_: 80, _of: std::marker::PhantomData };

    /// This will only write in a fresh object, so the writes are not visible
    /// from Turboshaft, and CanAllocate is enough.
    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmJSStringEqual {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmJSStringEqual {
    pub const kFunction: Builtin = builtin::WasmJSStringEqual;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kEliminatable, _of: std::marker::PhantomData };

    /// If the strings aren't flat, StringEqual could flatten them, which will
    /// allocate new strings.
    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmStringCompare {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmStringCompare {
    pub const kFunction: Builtin = builtin::WasmStringCompare;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kEliminatable, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmStringIndexOf {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmStringIndexOf {
    pub const kFunction: Builtin = builtin::WasmStringIndexOf;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kEliminatable, _of: std::marker::PhantomData };

    /// StringIndexOf does a ToString on the receiver, which can allocate a new
    /// string.
    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmStringToLowerCaseIntl {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmStringToLowerCaseIntl {
    pub const kFunction: Builtin = builtin::WasmStringToLowerCaseIntl;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> = Flags::<u8, u8> { mask_: 80, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmStringAsWtf8 {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmStringAsWtf8 {
    pub const kFunction: Builtin = builtin::WasmStringAsWtf8;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kEliminatable, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmStringAsWtf16 {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmStringAsWtf16 {
    pub const kFunction: Builtin = builtin::WasmStringAsWtf16;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kEliminatable, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmAllocateDescriptorStruct {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmAllocateDescriptorStruct {
    pub const kFunction: Builtin = builtin::WasmAllocateDescriptorStruct;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kEliminatable, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 48 },
        consumes: EffectDimensions { bits: 112 },
        bits: 3,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmGetOwnProperty {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmGetOwnProperty {
    pub const kFunction: Builtin = builtin::WasmGetOwnProperty;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> = Flags::<u8, u8> { mask_: Operator::kNoThrow, _of: std::marker::PhantomData };

    /// Can allocate a HeapNumber when it encounters a MutableHeapNumber. This
    /// won't happen in practice, but can-allocate verification detects it.
    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 17 },
        consumes: EffectDimensions { bits: 100 },
        bits: 3,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmRethrow {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmRethrow {
    pub const kFunction: Builtin = builtin::WasmRethrow;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 64 },
        consumes: EffectDimensions { bits: 76 },
        bits: 4,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmThrowRef {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmThrowRef {
    pub const kFunction: Builtin = builtin::WasmThrowRef;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmMemoryGrow {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmMemoryGrow {
    pub const kFunction: Builtin = builtin::WasmMemoryGrow;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 31 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmStringFromCodePoint {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmStringFromCodePoint {
    pub const kFunction: Builtin = builtin::WasmStringFromCodePoint;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> = Flags::<u8, u8> { mask_: 80, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmStringNewWtf8Array {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmStringNewWtf8Array {
    pub const kFunction: Builtin = builtin::WasmStringNewWtf8Array;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> = Flags::<u8, u8> { mask_: Operator::kNoDeopt, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmStringNewWtf16Array {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmStringNewWtf16Array {
    pub const kFunction: Builtin = builtin::WasmStringNewWtf16Array;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> = Flags::<u8, u8> { mask_: Operator::kNoDeopt, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmStringViewWtf8Slice {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmStringViewWtf8Slice {
    pub const kFunction: Builtin = builtin::WasmStringViewWtf8Slice;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kEliminatable, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmStringViewWtf16Slice {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmStringViewWtf16Slice {
    pub const kFunction: Builtin = builtin::WasmStringViewWtf16Slice;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kEliminatable, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmStringSliceShared {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmStringSliceShared {
    pub const kFunction: Builtin = builtin::WasmStringSliceShared;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kEliminatable, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmStringEncodeWtf8Array {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmStringEncodeWtf8Array {
    pub const kFunction: Builtin = builtin::WasmStringEncodeWtf8Array;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> = Flags::<u8, u8> { mask_: Operator::kNoDeopt, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 87 },
        consumes: EffectDimensions { bits: 109 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmStringToUtf8Array {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmStringToUtf8Array {
    pub const kFunction: Builtin = builtin::WasmStringToUtf8Array;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> = Flags::<u8, u8> { mask_: Operator::kNoDeopt, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmStringEncodeWtf16Array {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmStringEncodeWtf16Array {
    pub const kFunction: Builtin = builtin::WasmStringEncodeWtf16Array;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> = Flags::<u8, u8> { mask_: Operator::kNoDeopt, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 87 },
        consumes: EffectDimensions { bits: 109 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmFloat64ToString {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmFloat64ToString {
    pub const kFunction: Builtin = builtin::WasmFloat64ToString;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kEliminatable, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 16 },
        consumes: EffectDimensions { bits: 96 },
        bits: 2,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmIntToString {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmIntToString {
    pub const kFunction: Builtin = builtin::WasmIntToString;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> = Flags::<u8, u8> { mask_: Operator::kNoDeopt, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmStringToDouble {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmStringToDouble {
    pub const kFunction: Builtin = builtin::WasmStringToDouble;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kEliminatable, _of: std::marker::PhantomData };

    /// Can flatten the string, causing allocation.
    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmAllocateFixedArray {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmAllocateFixedArray {
    pub const kFunction: Builtin = builtin::WasmAllocateFixedArray;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };

    /// Returns an uninitialized array whose elements are filled by later
    /// initializing stores, so the allocation must stay anchored (as for
    /// WasmAllocateDescriptorStruct) and not float across a trap.
    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 48 },
        consumes: EffectDimensions { bits: 112 },
        bits: 3,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmThrow {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmThrow {
    pub const kFunction: Builtin = builtin::WasmThrow;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmI32AtomicWait {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmI32AtomicWait {
    pub const kFunction: Builtin = builtin::WasmI32AtomicWait;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmI64AtomicWait {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmI64AtomicWait {
    pub const kFunction: Builtin = builtin::WasmI64AtomicWait;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmManagedObjectWait32 {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmManagedObjectWait32 {
    pub const kFunction: Builtin = builtin::WasmManagedObjectWait32;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmManagedObjectWait64 {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmManagedObjectWait64 {
    pub const kFunction: Builtin = builtin::WasmManagedObjectWait64;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmManagedObjectWaitRef {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmManagedObjectWaitRef {
    pub const kFunction: Builtin = builtin::WasmManagedObjectWaitRef;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmWaitqueueNew {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmWaitqueueNew {
    pub const kFunction: Builtin = builtin::WasmWaitqueueNew;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 16 },
        consumes: EffectDimensions { bits: 96 },
        bits: 3,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmFunctionTableGet {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmFunctionTableGet {
    pub const kFunction: Builtin = builtin::WasmFunctionTableGet;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmTableSetFuncRef {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmTableSetFuncRef {
    pub const kFunction: Builtin = builtin::WasmTableSetFuncRef;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmTableSet {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmTableSet {
    pub const kFunction: Builtin = builtin::WasmTableSet;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmTableInit {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmTableInit {
    pub const kFunction: Builtin = builtin::WasmTableInit;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmTableCopy {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmTableCopy {
    pub const kFunction: Builtin = builtin::WasmTableCopy;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmTableGrow {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmTableGrow {
    pub const kFunction: Builtin = builtin::WasmTableGrow;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 31 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmTableFill {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmTableFill {
    pub const kFunction: Builtin = builtin::WasmTableFill;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmArrayNewSegment {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmArrayNewSegment {
    pub const kFunction: Builtin = builtin::WasmArrayNewSegment;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmArrayInitSegment {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmArrayInitSegment {
    pub const kFunction: Builtin = builtin::WasmArrayInitSegment;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 87 },
        consumes: EffectDimensions { bits: 109 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmStringNewWtf8 {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmStringNewWtf8 {
    pub const kFunction: Builtin = builtin::WasmStringNewWtf8;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> = Flags::<u8, u8> { mask_: Operator::kNoDeopt, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmStringNewWtf16 {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmStringNewWtf16 {
    pub const kFunction: Builtin = builtin::WasmStringNewWtf16;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> = Flags::<u8, u8> { mask_: Operator::kNoDeopt, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmStringFromDataSegment {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmStringFromDataSegment {
    pub const kFunction: Builtin = builtin::WasmStringFromDataSegment;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> = Flags::<u8, u8> { mask_: Operator::kNoDeopt, _of: std::marker::PhantomData };

    /// No "CanReadMemory" because data segments are immutable.
    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmStringConst {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmStringConst {
    pub const kFunction: Builtin = builtin::WasmStringConst;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> = Flags::<u8, u8> { mask_: 96, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 17 },
        consumes: EffectDimensions { bits: 100 },
        bits: 2,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmStringMeasureUtf8 {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmStringMeasureUtf8 {
    pub const kFunction: Builtin = builtin::WasmStringMeasureUtf8;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kEliminatable, _of: std::marker::PhantomData };

    /// Can flatten the string, causing allocation.
    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmStringMeasureWtf8 {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmStringMeasureWtf8 {
    pub const kFunction: Builtin = builtin::WasmStringMeasureWtf8;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kEliminatable, _of: std::marker::PhantomData };

    /// Can flatten the string, causing allocation.
    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmStringEncodeWtf8 {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmStringEncodeWtf8 {
    pub const kFunction: Builtin = builtin::WasmStringEncodeWtf8;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> = Flags::<u8, u8> { mask_: Operator::kNoDeopt, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmStringEncodeWtf16 {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmStringEncodeWtf16 {
    pub const kFunction: Builtin = builtin::WasmStringEncodeWtf16;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> = Flags::<u8, u8> { mask_: Operator::kNoDeopt, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmStringIsUSVSequence {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmStringIsUSVSequence {
    pub const kFunction: Builtin = builtin::WasmStringIsUSVSequence;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kEliminatable, _of: std::marker::PhantomData };

    /// Can flatten the string, causing allocation.
    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmStringViewWtf8Advance {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmStringViewWtf8Advance {
    pub const kFunction: Builtin = builtin::WasmStringViewWtf8Advance;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kEliminatable, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 3 },
        consumes: EffectDimensions { bits: 76 },
        bits: 0,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmStringViewWtf8Encode {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmStringViewWtf8Encode {
    pub const kFunction: Builtin = builtin::WasmStringViewWtf8Encode;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> = Flags::<u8, u8> { mask_: Operator::kNoDeopt, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmStringViewWtf16Encode {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmStringViewWtf16Encode {
    pub const kFunction: Builtin = builtin::WasmStringViewWtf16Encode;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> = Flags::<u8, u8> { mask_: Operator::kNoDeopt, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmStringViewWtf16GetCodeUnit {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmStringViewWtf16GetCodeUnit {
    pub const kFunction: Builtin = builtin::WasmStringViewWtf16GetCodeUnit;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> = Flags::<u8, u8> { mask_: 80, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmStringCodePointAt {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmStringCodePointAt {
    pub const kFunction: Builtin = builtin::WasmStringCodePointAt;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> = Flags::<u8, u8> { mask_: 80, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmStringAsIter {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmStringAsIter {
    pub const kFunction: Builtin = builtin::WasmStringAsIter;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kEliminatable, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 16 },
        consumes: EffectDimensions { bits: 96 },
        bits: 3,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmStringViewIterNext {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmStringViewIterNext {
    pub const kFunction: Builtin = builtin::WasmStringViewIterNext;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kEliminatable, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 23 },
        consumes: EffectDimensions { bits: 109 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmStringViewIterAdvance {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmStringViewIterAdvance {
    pub const kFunction: Builtin = builtin::WasmStringViewIterAdvance;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kEliminatable, _of: std::marker::PhantomData };

    /// Can flatten the string, causing allocation.
    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 23 },
        consumes: EffectDimensions { bits: 109 },
        bits: 6,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmStringViewIterRewind {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmStringViewIterRewind {
    pub const kFunction: Builtin = builtin::WasmStringViewIterRewind;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kEliminatable, _of: std::marker::PhantomData };

    /// Can flatten the string, causing allocation.
    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 23 },
        consumes: EffectDimensions { bits: 109 },
        bits: 6,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmStringViewIterSlice {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmStringViewIterSlice {
    pub const kFunction: Builtin = builtin::WasmStringViewIterSlice;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kEliminatable, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 19 },
        consumes: EffectDimensions { bits: 108 },
        bits: 2,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmStringHash {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmStringHash {
    pub const kFunction: Builtin = builtin::WasmStringHash;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kEliminatable, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 3 },
        consumes: EffectDimensions { bits: 76 },
        bits: 0,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_ThrowDataViewDetachedError {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_ThrowDataViewDetachedError {
    pub const kFunction: Builtin = builtin::ThrowDataViewDetachedError;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_ThrowDataViewOutOfBounds {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_ThrowDataViewOutOfBounds {
    pub const kFunction: Builtin = builtin::ThrowDataViewOutOfBounds;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_ThrowDataViewTypeError {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_ThrowDataViewTypeError {
    pub const kFunction: Builtin = builtin::ThrowDataViewTypeError;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_ThrowIndexOfCalledOnNull {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_ThrowIndexOfCalledOnNull {
    pub const kFunction: Builtin = builtin::ThrowIndexOfCalledOnNull;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> = Flags::<u8, u8> { mask_: Operator::kNoWrite, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_ThrowToLowerCaseCalledOnNull {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_ThrowToLowerCaseCalledOnNull {
    pub const kFunction: Builtin = builtin::ThrowToLowerCaseCalledOnNull;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> = Flags::<u8, u8> { mask_: Operator::kNoWrite, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmFastApiCallTypeCheckAndUpdateIC {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmFastApiCallTypeCheckAndUpdateIC {
    pub const kFunction: Builtin = builtin::WasmFastApiCallTypeCheckAndUpdateIC;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> = Flags::<u8, u8> { mask_: Operator::kNoWrite, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 83 },
        consumes: EffectDimensions { bits: 108 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmPropagateException {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmPropagateException {
    pub const kFunction: Builtin = builtin::WasmPropagateException;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmFXResume {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmFXResume {
    pub const kFunction: Builtin = builtin::WasmFXResume;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmFXResumeThrow {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmFXResumeThrow {
    pub const kFunction: Builtin = builtin::WasmFXResumeThrow;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmFXResumeThrowRef {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmFXResumeThrowRef {
    pub const kFunction: Builtin = builtin::WasmFXResumeThrowRef;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmFXSuspend {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmFXSuspend {
    pub const kFunction: Builtin = builtin::WasmFXSuspend;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCallDescriptor_WasmFXSwitch {
    pub _empty: u8,
}

impl BuiltinCallDescriptor_WasmFXSwitch {
    pub const kFunction: Builtin = builtin::WasmFXSwitch;

    pub const kNeedsFrameState: bool = false;

    pub const kProperties: Flags<u8> =
        Flags::<u8, u8> { mask_: Operator::kNoProperties, _of: std::marker::PhantomData };

    pub const kEffects: OpEffects = OpEffects {
        produces: EffectDimensions { bits: 95 },
        consumes: EffectDimensions { bits: 111 },
        bits: 7,
        unused_padding_2: 0,
    };
}
