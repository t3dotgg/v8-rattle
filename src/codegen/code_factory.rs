// Copyright 2012 the V8 project authors. All rights reserved.
// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/code-factory.cc, src/codegen/code-factory.h

use crate::builtin_definitions::builtin;
use crate::src::base::logging::unreachable;
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::callable::Callable;
use crate::src::common::globals::{ArgvMode, ConvertReceiverMode, ScopeType, TypeofMode};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle_2};
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::code::Code;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::type_hints::StringAddFlags;
use rt::{Place as _, Ptr, Text as _};

/// For array_no_argument_constructor and array_single_argument_constructor.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AllocationSiteOverrideMode {
    DONT_OVERRIDE,
    DISABLE_ALLOCATION_SITES,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeFactory {
    pub _empty: u8,
}

impl CodeFactory {
    /// c_entry has var-args semantics (all the arguments are passed on the
    /// stack and the arguments count is passed via register) which currently
    /// can't be expressed in CallInterfaceDescriptor. Therefore only the code
    /// is exported here.
    pub unsafe fn runtime_c_entry(
        isolate: Ptr<Isolate>,
        result_size: i32,
        switch_to_central_stack: bool,
    ) -> DirectHandle<Code> {
        DirectHandle::from_handle(Self::c_entry(isolate, result_size, ArgvMode::Stack, false, switch_to_central_stack))
    }

    pub unsafe fn c_entry(
        isolate: Ptr<Isolate>,
        result_size: i32,
        argv_mode: ArgvMode,
        builtin_exit_frame: bool,
        switch_to_central_stack: bool,
    ) -> Handle_2<Code> {
        let builtin = Builtins::CEntry(result_size, argv_mode, builtin_exit_frame, switch_to_central_stack);
        isolate.builtins().code_handle(builtin)
    }

    /// Initial states for ICs.
    pub unsafe fn load_global_ic(isolate: Ptr<Isolate>, typeof_mode: TypeofMode) -> Callable {
        Builtins::CallableFor(isolate, Builtins::LoadGlobalIC(typeof_mode))
    }

    pub unsafe fn load_global_ic_in_optimized_code(isolate: Ptr<Isolate>, typeof_mode: TypeofMode) -> Callable {
        Builtins::CallableFor(isolate, Builtins::LoadGlobalICInOptimizedCode(typeof_mode))
    }

    pub unsafe fn define_named_own_ic(isolate: Ptr<Isolate>) -> Callable {
        Builtins::CallableFor(isolate, builtin::DefineNamedOwnICTrampoline)
    }

    pub unsafe fn define_named_own_ic_in_optimized_code(isolate: Ptr<Isolate>) -> Callable {
        Builtins::CallableFor(isolate, builtin::DefineNamedOwnIC)
    }

    pub unsafe fn define_named_own_in_literal_ic(isolate: Ptr<Isolate>) -> Callable {
        Builtins::CallableFor(isolate, builtin::DefineNamedOwnInLiteralICTrampoline)
    }

    pub unsafe fn define_named_own_in_literal_ic_in_optimized_code(isolate: Ptr<Isolate>) -> Callable {
        Builtins::CallableFor(isolate, builtin::DefineNamedOwnInLiteralIC)
    }

    pub unsafe fn string_add(isolate: Ptr<Isolate>, flags: StringAddFlags) -> Callable {
        Builtins::CallableFor(isolate, Builtins::StringAdd(flags))
    }

    pub unsafe fn fast_new_function_context(isolate: Ptr<Isolate>, scope_type: ScopeType) -> Callable {
        match scope_type {
            ScopeType::EVAL_SCOPE => Builtins::CallableFor(isolate, builtin::FastNewFunctionContextEval),
            ScopeType::FUNCTION_SCOPE => Builtins::CallableFor(isolate, builtin::FastNewFunctionContextFunction),
            _ => unreachable!(),
        }
    }

    pub unsafe fn call(isolate: Ptr<Isolate>, mode: ConvertReceiverMode) -> Callable {
        Builtins::CallableFor(isolate, Builtins::Call(mode))
    }

    /// TODO(ishell): not used, remove.
    pub unsafe fn call_with_feedback(isolate: Ptr<Isolate>, mode: ConvertReceiverMode) -> Callable {
        match mode {
            ConvertReceiverMode::NullOrUndefined => {
                Builtins::CallableFor(isolate, builtin::Call_ReceiverIsNullOrUndefined_WithFeedback)
            }
            ConvertReceiverMode::NotNullOrUndefined => {
                Builtins::CallableFor(isolate, builtin::Call_ReceiverIsNotNullOrUndefined_WithFeedback)
            }
            ConvertReceiverMode::Any => Builtins::CallableFor(isolate, builtin::Call_ReceiverIsAny_WithFeedback),
        }
    }

    pub unsafe fn call_with_array_like(isolate: Ptr<Isolate>) -> Callable {
        Builtins::CallableFor(isolate, builtin::CallWithArrayLike)
    }

    pub unsafe fn call_with_spread(isolate: Ptr<Isolate>) -> Callable {
        Builtins::CallableFor(isolate, builtin::CallWithSpread)
    }

    pub unsafe fn call_function(isolate: Ptr<Isolate>, mode: ConvertReceiverMode) -> Callable {
        Builtins::CallableFor(isolate, Builtins::CallFunction(mode))
    }

    pub unsafe fn call_forward_varargs(isolate: Ptr<Isolate>) -> Callable {
        Builtins::CallableFor(isolate, builtin::CallForwardVarargs)
    }

    pub unsafe fn call_function_forward_varargs(isolate: Ptr<Isolate>) -> Callable {
        Builtins::CallableFor(isolate, builtin::CallFunctionForwardVarargs)
    }

    pub unsafe fn construct(isolate: Ptr<Isolate>) -> Callable { Builtins::CallableFor(isolate, builtin::Construct) }

    pub unsafe fn construct_with_spread(isolate: Ptr<Isolate>) -> Callable {
        Builtins::CallableFor(isolate, builtin::ConstructWithSpread)
    }

    pub unsafe fn construct_forward_varargs(isolate: Ptr<Isolate>) -> Callable {
        Builtins::CallableFor(isolate, builtin::ConstructForwardVarargs)
    }

    pub unsafe fn construct_function_forward_varargs(isolate: Ptr<Isolate>) -> Callable {
        Builtins::CallableFor(isolate, builtin::ConstructFunctionForwardVarargs)
    }

    pub unsafe fn array_no_argument_constructor(
        isolate: Ptr<Isolate>,
        kind: ElementsKind,
        override_mode: AllocationSiteOverrideMode,
    ) -> Callable {
        if matches!(override_mode, AllocationSiteOverrideMode::DONT_OVERRIDE) && AllocationSite::should_track(kind) {
            match kind {
                ElementsKind::PACKED_SMI_ELEMENTS => {
                    Builtins::CallableFor(isolate, builtin::ArrayNoArgumentConstructor_PackedSmi_DontOverride)
                }
                ElementsKind::HOLEY_SMI_ELEMENTS => {
                    Builtins::CallableFor(isolate, builtin::ArrayNoArgumentConstructor_HoleySmi_DontOverride)
                }
                ElementsKind::PACKED_ELEMENTS => {
                    Builtins::CallableFor(isolate, builtin::ArrayNoArgumentConstructor_Packed_DontOverride)
                }
                ElementsKind::PACKED_DOUBLE_ELEMENTS => {
                    Builtins::CallableFor(isolate, builtin::ArrayNoArgumentConstructor_PackedDouble_DontOverride)
                }
                ElementsKind::HOLEY_DOUBLE_ELEMENTS => {
                    Builtins::CallableFor(isolate, builtin::ArrayNoArgumentConstructor_HoleyDouble_DontOverride)
                }
                _ => unreachable!(),
            }
        } else {
            rt::dcheck!(
                matches!(override_mode, AllocationSiteOverrideMode::DISABLE_ALLOCATION_SITES)
                    || !AllocationSite::should_track(kind)
            );
            match kind {
                ElementsKind::PACKED_SMI_ELEMENTS => {
                    Builtins::CallableFor(isolate, builtin::ArrayNoArgumentConstructor_PackedSmi_DisableAllocationSites)
                }
                ElementsKind::HOLEY_SMI_ELEMENTS => {
                    Builtins::CallableFor(isolate, builtin::ArrayNoArgumentConstructor_HoleySmi_DisableAllocationSites)
                }
                ElementsKind::PACKED_ELEMENTS => {
                    Builtins::CallableFor(isolate, builtin::ArrayNoArgumentConstructor_Packed_DisableAllocationSites)
                }
                ElementsKind::HOLEY_ELEMENTS => {
                    Builtins::CallableFor(isolate, builtin::ArrayNoArgumentConstructor_Holey_DisableAllocationSites)
                }
                ElementsKind::PACKED_DOUBLE_ELEMENTS => Builtins::CallableFor(
                    isolate,
                    builtin::ArrayNoArgumentConstructor_PackedDouble_DisableAllocationSites,
                ),
                ElementsKind::HOLEY_DOUBLE_ELEMENTS => Builtins::CallableFor(
                    isolate,
                    builtin::ArrayNoArgumentConstructor_HoleyDouble_DisableAllocationSites,
                ),
                _ => unreachable!(),
            }
        }
    }

    pub unsafe fn array_single_argument_constructor(
        isolate: Ptr<Isolate>,
        kind: ElementsKind,
        override_mode: AllocationSiteOverrideMode,
    ) -> Callable {
        if matches!(override_mode, AllocationSiteOverrideMode::DONT_OVERRIDE) && AllocationSite::should_track(kind) {
            match kind {
                ElementsKind::PACKED_SMI_ELEMENTS => {
                    Builtins::CallableFor(isolate, builtin::ArraySingleArgumentConstructor_PackedSmi_DontOverride)
                }
                ElementsKind::HOLEY_SMI_ELEMENTS => {
                    Builtins::CallableFor(isolate, builtin::ArraySingleArgumentConstructor_HoleySmi_DontOverride)
                }
                ElementsKind::PACKED_ELEMENTS => {
                    Builtins::CallableFor(isolate, builtin::ArraySingleArgumentConstructor_Packed_DontOverride)
                }
                ElementsKind::PACKED_DOUBLE_ELEMENTS => {
                    Builtins::CallableFor(isolate, builtin::ArraySingleArgumentConstructor_PackedDouble_DontOverride)
                }
                ElementsKind::HOLEY_DOUBLE_ELEMENTS => {
                    Builtins::CallableFor(isolate, builtin::ArraySingleArgumentConstructor_HoleyDouble_DontOverride)
                }
                _ => unreachable!(),
            }
        } else {
            rt::dcheck!(
                matches!(override_mode, AllocationSiteOverrideMode::DISABLE_ALLOCATION_SITES)
                    || !AllocationSite::should_track(kind)
            );
            match kind {
                ElementsKind::PACKED_SMI_ELEMENTS => Builtins::CallableFor(
                    isolate,
                    builtin::ArraySingleArgumentConstructor_PackedSmi_DisableAllocationSites,
                ),
                ElementsKind::HOLEY_SMI_ELEMENTS => Builtins::CallableFor(
                    isolate,
                    builtin::ArraySingleArgumentConstructor_HoleySmi_DisableAllocationSites,
                ),
                ElementsKind::PACKED_ELEMENTS => Builtins::CallableFor(
                    isolate,
                    builtin::ArraySingleArgumentConstructor_Packed_DisableAllocationSites,
                ),
                ElementsKind::HOLEY_ELEMENTS => {
                    Builtins::CallableFor(isolate, builtin::ArraySingleArgumentConstructor_Holey_DisableAllocationSites)
                }
                ElementsKind::PACKED_DOUBLE_ELEMENTS => Builtins::CallableFor(
                    isolate,
                    builtin::ArraySingleArgumentConstructor_PackedDouble_DisableAllocationSites,
                ),
                ElementsKind::HOLEY_DOUBLE_ELEMENTS => Builtins::CallableFor(
                    isolate,
                    builtin::ArraySingleArgumentConstructor_HoleyDouble_DisableAllocationSites,
                ),
                _ => unreachable!(),
            }
        }
    }
}
