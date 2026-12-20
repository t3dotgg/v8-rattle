// Copyright 2012 the V8 project authors. All rights reserved.
// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/code-factory.cc, src/codegen/code-factory.h

use crate::builtin_definitions::builtin;
use crate::src::base::logging::V8_Fatal;
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::callable::Callable;
use crate::src::common::globals::{
    ArgvMode, ConvertReceiverMode, EVAL_SCOPE, FUNCTION_SCOPE, ScopeType, TypeofMode, argv_mode, convert_receiver_mode,
};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::code::Code;
use crate::src::objects::elements_kind::{
    ElementsKind, HOLEY_DOUBLE_ELEMENTS, HOLEY_ELEMENTS, HOLEY_SMI_ELEMENTS, PACKED_DOUBLE_ELEMENTS, PACKED_ELEMENTS,
    PACKED_SMI_ELEMENTS,
};
use crate::src::objects::type_hints::StringAddFlags;

impl CodeFactory {
    // static
    pub unsafe fn RuntimeCEntry(
        isolate: *mut Isolate,
        result_size: i32,
        switch_to_central_stack: bool,
    ) -> DirectHandle<Code> {
        DirectHandle::<Code>::internal_new_T_674_f08ef(Self::CEntry(
            isolate,
            result_size,
            argv_mode::kStack,
            false,
            switch_to_central_stack,
        ))
    }

    // static
    pub unsafe fn CEntry(
        isolate: *mut Isolate,
        result_size: i32,
        argv_mode: ArgvMode,
        builtin_exit_frame: bool,
        switch_to_central_stack: bool,
    ) -> Handle<Code> {
        let builtin = Builtins::CEntry(result_size, argv_mode, builtin_exit_frame, switch_to_central_stack);
        Builtins::code_handle(Isolate::builtins(isolate), builtin)
    }

    // static
    pub unsafe fn LoadGlobalIC(isolate: *mut Isolate, typeof_mode: TypeofMode) -> Callable {
        Builtins::CallableFor(isolate, Builtins::LoadGlobalIC(typeof_mode))
    }

    // static
    pub unsafe fn LoadGlobalICInOptimizedCode(isolate: *mut Isolate, typeof_mode: TypeofMode) -> Callable {
        Builtins::CallableFor(isolate, Builtins::LoadGlobalICInOptimizedCode(typeof_mode))
    }

    pub unsafe fn DefineNamedOwnIC(isolate: *mut Isolate) -> Callable {
        Builtins::CallableFor(isolate, builtin::DefineNamedOwnICTrampoline)
    }

    pub unsafe fn DefineNamedOwnICInOptimizedCode(isolate: *mut Isolate) -> Callable {
        Builtins::CallableFor(isolate, builtin::DefineNamedOwnIC)
    }

    pub unsafe fn DefineNamedOwnInLiteralIC(isolate: *mut Isolate) -> Callable {
        Builtins::CallableFor(isolate, builtin::DefineNamedOwnInLiteralICTrampoline)
    }

    pub unsafe fn DefineNamedOwnInLiteralICInOptimizedCode(isolate: *mut Isolate) -> Callable {
        Builtins::CallableFor(isolate, builtin::DefineNamedOwnInLiteralIC)
    }

    // static
    pub unsafe fn StringAdd(isolate: *mut Isolate, flags: StringAddFlags) -> Callable {
        Builtins::CallableFor(isolate, Builtins::StringAdd(flags))
    }

    // static
    pub unsafe fn FastNewFunctionContext(isolate: *mut Isolate, scope_type: ScopeType) -> Callable {
        match scope_type {
            EVAL_SCOPE => Builtins::CallableFor(isolate, builtin::FastNewFunctionContextEval),
            FUNCTION_SCOPE => Builtins::CallableFor(isolate, builtin::FastNewFunctionContextFunction),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    // static
    pub unsafe fn Call(isolate: *mut Isolate, mode: ConvertReceiverMode) -> Callable {
        Builtins::CallableFor(isolate, Builtins::Call(mode))
    }

    // static
    pub unsafe fn Call_WithFeedback(isolate: *mut Isolate, mode: ConvertReceiverMode) -> Callable {
        match mode {
            convert_receiver_mode::kNullOrUndefined => {
                return Builtins::CallableFor(isolate, builtin::Call_ReceiverIsNullOrUndefined_WithFeedback);
            }
            convert_receiver_mode::kNotNullOrUndefined => {
                return Builtins::CallableFor(isolate, builtin::Call_ReceiverIsNotNullOrUndefined_WithFeedback);
            }
            convert_receiver_mode::kAny => {
                return Builtins::CallableFor(isolate, builtin::Call_ReceiverIsAny_WithFeedback);
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    // static
    pub unsafe fn CallWithArrayLike(isolate: *mut Isolate) -> Callable {
        Builtins::CallableFor(isolate, builtin::CallWithArrayLike)
    }

    // static
    pub unsafe fn CallWithSpread(isolate: *mut Isolate) -> Callable {
        Builtins::CallableFor(isolate, builtin::CallWithSpread)
    }

    // static
    pub unsafe fn CallFunction(isolate: *mut Isolate, mode: ConvertReceiverMode) -> Callable {
        Builtins::CallableFor(isolate, Builtins::CallFunction(mode))
    }

    // static
    pub unsafe fn CallForwardVarargs(isolate: *mut Isolate) -> Callable {
        Builtins::CallableFor(isolate, builtin::CallForwardVarargs)
    }

    // static
    pub unsafe fn CallFunctionForwardVarargs(isolate: *mut Isolate) -> Callable {
        Builtins::CallableFor(isolate, builtin::CallFunctionForwardVarargs)
    }

    // static
    pub unsafe fn Construct(isolate: *mut Isolate) -> Callable { Builtins::CallableFor(isolate, builtin::Construct) }

    // static
    pub unsafe fn ConstructWithSpread(isolate: *mut Isolate) -> Callable {
        Builtins::CallableFor(isolate, builtin::ConstructWithSpread)
    }

    // static
    pub unsafe fn ConstructForwardVarargs(isolate: *mut Isolate) -> Callable {
        Builtins::CallableFor(isolate, builtin::ConstructForwardVarargs)
    }

    // static
    pub unsafe fn ConstructFunctionForwardVarargs(isolate: *mut Isolate) -> Callable {
        Builtins::CallableFor(isolate, builtin::ConstructFunctionForwardVarargs)
    }

    // static
    pub unsafe fn ArrayNoArgumentConstructor(
        isolate: *mut Isolate,
        kind: ElementsKind,
        override_mode: AllocationSiteOverrideMode,
    ) -> Callable {
        if override_mode == DONT_OVERRIDE && AllocationSite::ShouldTrack(kind) {
            match kind {
                PACKED_SMI_ELEMENTS => {
                    Builtins::CallableFor(isolate, builtin::ArrayNoArgumentConstructor_PackedSmi_DontOverride)
                }
                HOLEY_SMI_ELEMENTS => {
                    Builtins::CallableFor(isolate, builtin::ArrayNoArgumentConstructor_HoleySmi_DontOverride)
                }
                PACKED_ELEMENTS => {
                    Builtins::CallableFor(isolate, builtin::ArrayNoArgumentConstructor_Packed_DontOverride)
                }
                PACKED_DOUBLE_ELEMENTS => {
                    Builtins::CallableFor(isolate, builtin::ArrayNoArgumentConstructor_PackedDouble_DontOverride)
                }
                HOLEY_DOUBLE_ELEMENTS => {
                    Builtins::CallableFor(isolate, builtin::ArrayNoArgumentConstructor_HoleyDouble_DontOverride)
                }
                _ => rt::fatal!(V8_Fatal, c"unreachable code"),
            }
        } else {
            match kind {
                PACKED_SMI_ELEMENTS => {
                    Builtins::CallableFor(isolate, builtin::ArrayNoArgumentConstructor_PackedSmi_DisableAllocationSites)
                }
                HOLEY_SMI_ELEMENTS => {
                    Builtins::CallableFor(isolate, builtin::ArrayNoArgumentConstructor_HoleySmi_DisableAllocationSites)
                }
                PACKED_ELEMENTS => {
                    Builtins::CallableFor(isolate, builtin::ArrayNoArgumentConstructor_Packed_DisableAllocationSites)
                }
                HOLEY_ELEMENTS => {
                    Builtins::CallableFor(isolate, builtin::ArrayNoArgumentConstructor_Holey_DisableAllocationSites)
                }
                PACKED_DOUBLE_ELEMENTS => Builtins::CallableFor(
                    isolate,
                    builtin::ArrayNoArgumentConstructor_PackedDouble_DisableAllocationSites,
                ),
                HOLEY_DOUBLE_ELEMENTS => Builtins::CallableFor(
                    isolate,
                    builtin::ArrayNoArgumentConstructor_HoleyDouble_DisableAllocationSites,
                ),
                _ => rt::fatal!(V8_Fatal, c"unreachable code"),
            }
        }
    }

    // static
    pub unsafe fn ArraySingleArgumentConstructor(
        isolate: *mut Isolate,
        kind: ElementsKind,
        override_mode: AllocationSiteOverrideMode,
    ) -> Callable {
        if override_mode == DONT_OVERRIDE && AllocationSite::ShouldTrack(kind) {
            match kind {
                PACKED_SMI_ELEMENTS => {
                    Builtins::CallableFor(isolate, builtin::ArraySingleArgumentConstructor_PackedSmi_DontOverride)
                }
                HOLEY_SMI_ELEMENTS => {
                    Builtins::CallableFor(isolate, builtin::ArraySingleArgumentConstructor_HoleySmi_DontOverride)
                }
                PACKED_ELEMENTS => {
                    Builtins::CallableFor(isolate, builtin::ArraySingleArgumentConstructor_Packed_DontOverride)
                }
                PACKED_DOUBLE_ELEMENTS => {
                    Builtins::CallableFor(isolate, builtin::ArraySingleArgumentConstructor_PackedDouble_DontOverride)
                }
                HOLEY_DOUBLE_ELEMENTS => {
                    Builtins::CallableFor(isolate, builtin::ArraySingleArgumentConstructor_HoleyDouble_DontOverride)
                }
                _ => rt::fatal!(V8_Fatal, c"unreachable code"),
            }
        } else {
            match kind {
                PACKED_SMI_ELEMENTS => Builtins::CallableFor(
                    isolate,
                    builtin::ArraySingleArgumentConstructor_PackedSmi_DisableAllocationSites,
                ),
                HOLEY_SMI_ELEMENTS => Builtins::CallableFor(
                    isolate,
                    builtin::ArraySingleArgumentConstructor_HoleySmi_DisableAllocationSites,
                ),
                PACKED_ELEMENTS => Builtins::CallableFor(
                    isolate,
                    builtin::ArraySingleArgumentConstructor_Packed_DisableAllocationSites,
                ),
                HOLEY_ELEMENTS => {
                    Builtins::CallableFor(isolate, builtin::ArraySingleArgumentConstructor_Holey_DisableAllocationSites)
                }
                PACKED_DOUBLE_ELEMENTS => Builtins::CallableFor(
                    isolate,
                    builtin::ArraySingleArgumentConstructor_PackedDouble_DisableAllocationSites,
                ),
                HOLEY_DOUBLE_ELEMENTS => Builtins::CallableFor(
                    isolate,
                    builtin::ArraySingleArgumentConstructor_HoleyDouble_DisableAllocationSites,
                ),
                _ => rt::fatal!(V8_Fatal, c"unreachable code"),
            }
        }
    }
}

// For ArrayNoArgumentConstructor and ArraySingleArgumentConstructor.
pub type AllocationSiteOverrideMode = u32;
pub const DONT_OVERRIDE: AllocationSiteOverrideMode = 0;
pub const DISABLE_ALLOCATION_SITES: AllocationSiteOverrideMode = 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeFactory {
    pub _empty: u8,
}
