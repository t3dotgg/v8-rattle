// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/flags.h

use std::marker::PhantomData;
use crate::lib::atomic::atomic;
use crate::lib::initializer_list::initializer_list;
use crate::src::base::flags::{
    CheckMapsFlags, DefineKeyedOwnPropertyFlags, DefineKeyedOwnPropertyInLiteralFlags, Flags,
    FlagsIsolateExecutionModeFlag, GCFlags, IsolateMarkingFlags, ParseFunctionFlags,
};
use crate::src::builtins::builtins::JSBuiltinStateFlag;
use crate::src::codegen::interface_descriptors::CallInterfaceDescriptorDataFlag;
use crate::src::common::globals::{
    DefineKeyedOwnPropertyFlag, DefineKeyedOwnPropertyInLiteralFlag, IsolateExecutionModeFlag, IsolateMarkingFlag,
};
use crate::src::compiler::js_call_reducer::JSCallReducerFlag;
use crate::src::compiler::js_native_context_specialization::JSNativeContextSpecializationFlag;
use crate::src::compiler::js_type_hint_lowering::JSTypeHintLoweringFlag;
use crate::src::compiler::linkage::CallDescriptorFlag;
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::scheduler::SchedulerFlag;
use crate::src::compiler::simplified_operator::CheckMapsFlag;
use crate::src::compiler::turbofan_typer::TyperFlag;
use crate::src::debug::debug_interface::NativeAccessorType;
use crate::src::heap::cppgc_js::cpp_heap::GarbageCollectionFlagValues;
use crate::src::heap::heap::GCFlag;
use crate::src::heap::memory_chunk::MemoryChunkFlag;
use crate::src::objects::js_regexp::JSRegExpFlag;
use crate::src::objects::string::Utf8EncodingFlag;
use crate::src::parsing::parser_base::ParseFunctionFlag;
use rt::{Place as _, Ptr, Text as _};

impl FlagsIsolateExecutionModeFlag {
    #[inline]
    pub unsafe fn new() -> Self { Self { mask: atomic::from_value(0), _of: PhantomData } }

    #[inline]
    pub unsafe fn from_flag_isolate_execution_mode_flag(flag: IsolateExecutionModeFlag) -> Self {
        Self { mask: atomic::from_value(flag as u8), _of: PhantomData }
    }

    /// NOLINTNEXTLINE
    #[inline]
    pub unsafe fn construct(&self, flags: initializer_list<IsolateExecutionModeFlag>) {
        *self.m() = Self::new();
        for flag in rt::values(flags.begin(), flags.end()) {
            self.mask.bitor_assign(flag as u8);
        }
    }

    #[inline]
    pub unsafe fn with_mask_isolate_execution_mode_flag(mask: u8) -> Self {
        Self { mask: atomic::from_value(mask), _of: PhantomData }
    }

    /// Sets or clears given flag.
    #[inline]
    pub unsafe fn set_isolate_execution_mode_flag(&self, flag: IsolateExecutionModeFlag, value: bool) -> Ptr<Self> {
        self.set_isolate_execution_mode_flag_2(Ptr::to(&mut Self::from_flag_isolate_execution_mode_flag(flag)), value)
    }

    /// Sets or clears given flags.
    #[inline]
    pub unsafe fn set_isolate_execution_mode_flag_2(&self, flags: Ptr<Self>, value: bool) -> Ptr<Self> {
        if value {
            return self.bitor_assign_2(flags);
        }
        let mut t = rt::room!(Self);
        self.bitand_assign_flags({
            flags.bitnot(t.p());
            t.p()
        })
    }

    #[inline]
    pub unsafe fn bitand_assign_flags(&self, flags: Ptr<Self>) -> Ptr<Self> {
        self.mask.bitand_assign(flags.mask.to_value());
        self.p()
    }

    #[inline]
    pub unsafe fn bitor_assign_2(&self, flags: Ptr<Self>) -> Ptr<Self> {
        self.mask.bitor_assign(flags.mask.to_value());
        self.p()
    }

    #[inline]
    pub unsafe fn bitnot(&self, ret: Ptr<Self>) {
        *ret.m() = Self::with_mask_isolate_execution_mode_flag(!self.mask.to_value());
    }

    /// NOLINTNEXTLINE
    #[inline]
    pub unsafe fn to_mask_type_isolate_execution_mode_flag(&self) -> u8 { self.mask.to_value() }
}

impl Flags<MemoryChunkFlag, usize> {
    #[inline]
    pub unsafe fn new() -> Self { Self { mask: 0, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_flag_memory_chunk_flag(flag: MemoryChunkFlag) -> Self {
        Self { mask: flag as usize, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn eq(self, flags: Self) -> bool { self.mask == flags.mask }

    #[inline]
    pub unsafe fn bitand_assign_flags(&self, flags: Self) -> Ptr<Self> {
        self.m().mask &= flags.mask;
        self.p()
    }

    #[inline]
    pub unsafe fn bitor_assign_2(&self, flags: Self) -> Ptr<Self> {
        self.m().mask |= flags.mask;
        self.p()
    }

    #[inline]
    pub unsafe fn bitnot(self) -> Self { Self::with_mask(!self.mask) }
}

impl Flags<NativeAccessorType, i32> {
    #[inline]
    pub unsafe fn from_flag_native_accessor_type(flag: NativeAccessorType) -> Self {
        Self { mask: flag as i32, _of: PhantomData }
    }
}

impl Flags<JSBuiltinStateFlag, i32> {
    #[inline]
    pub unsafe fn from_flag_js_builtin_state_flag(flag: JSBuiltinStateFlag) -> Self {
        Self { mask: flag as i32, _of: PhantomData }
    }
}

impl Flags<CallInterfaceDescriptorDataFlag, u32> {
    #[inline]
    pub unsafe fn from_flag_call_interface_descriptor_data_flag(flag: CallInterfaceDescriptorDataFlag) -> Self {
        Self { mask: flag as u32, _of: PhantomData }
    }
}

impl Flags<GarbageCollectionFlagValues, u8> {
    #[inline]
    pub unsafe fn from_flag_garbage_collection_flag_values(flag: GarbageCollectionFlagValues) -> Self {
        Self { mask: flag as u8, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn eq_2(self, flag: GarbageCollectionFlagValues) -> bool { self.mask as i32 == flag as i32 }
}

impl DefineKeyedOwnPropertyFlags {
    #[inline]
    pub unsafe fn from_flag_define_keyed_own_property_flag(flag: DefineKeyedOwnPropertyFlag) -> Self {
        Self { mask: flag as i32, _of: PhantomData }
    }
}

impl DefineKeyedOwnPropertyInLiteralFlags {
    #[inline]
    pub unsafe fn from_flag_define_keyed_own_property_in_literal_flag(
        flag: DefineKeyedOwnPropertyInLiteralFlag,
    ) -> Self {
        Self { mask: flag as i32, _of: PhantomData }
    }
}

impl GCFlags {
    #[inline]
    pub unsafe fn from_flag_gc_flag(flag: GCFlag) -> Self { Self { mask: flag as u8, _of: PhantomData } }
}

impl IsolateMarkingFlags {
    #[inline]
    pub unsafe fn from_flag_isolate_marking_flag(flag: IsolateMarkingFlag) -> Self {
        Self { mask: flag as u8, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn eq_2(self, flag: IsolateMarkingFlag) -> bool { self.mask as i32 == flag as i32 }

    #[inline]
    pub unsafe fn contains(self, flags: Self) -> bool { (self.mask & flags.mask) == flags.mask }
}

impl Flags<JSRegExpFlag, u32> {
    #[inline]
    pub unsafe fn from_flag_js_regexp_flag(flag: JSRegExpFlag) -> Self { Self { mask: flag as u32, _of: PhantomData } }
}

impl ParseFunctionFlags {
    #[inline]
    pub unsafe fn from_flag_parse_function_flag(flag: ParseFunctionFlag) -> Self {
        Self { mask: flag as u8, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn eq_2(self, flag: ParseFunctionFlag) -> bool { self.mask as i32 == flag as i32 }
}

impl Flags<Utf8EncodingFlag, i32> {
    #[inline]
    pub unsafe fn from_flag_utf8_encoding_flag(flag: Utf8EncodingFlag) -> Self {
        Self { mask: flag as i32, _of: PhantomData }
    }
}

impl Flags<CallDescriptorFlag, u32> {
    #[inline]
    pub unsafe fn from_flag_call_descriptor_flag(flag: CallDescriptorFlag) -> Self {
        Self { mask: flag as u32, _of: PhantomData }
    }
}

impl CheckMapsFlags {
    #[inline]
    pub unsafe fn from_flag_check_maps_flag(flag: CheckMapsFlag) -> Self { Self { mask: flag as u8, _of: PhantomData } }
}

impl Flags<JSCallReducerFlag, u32> {
    #[inline]
    pub unsafe fn from_flag_js_call_reducer_flag(flag: JSCallReducerFlag) -> Self {
        Self { mask: flag as u32, _of: PhantomData }
    }
}

impl Flags<JSNativeContextSpecializationFlag, u32> {
    #[inline]
    pub unsafe fn from_flag_js_native_context_specialization_flag(flag: JSNativeContextSpecializationFlag) -> Self {
        Self { mask: flag as u32, _of: PhantomData }
    }
}

impl Flags<JSTypeHintLoweringFlag, u32> {
    #[inline]
    pub unsafe fn from_flag_js_type_hint_lowering_flag(flag: JSTypeHintLoweringFlag) -> Self {
        Self { mask: flag as u32, _of: PhantomData }
    }
}

impl Flags<OperatorProperty, u8> {
    #[inline]
    pub unsafe fn from_flag_operator_property(flag: OperatorProperty) -> Self {
        Self { mask: flag as u8, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn eq_2(self, flag: OperatorProperty) -> bool { self.mask as i32 == flag as i32 }
}

impl Flags<SchedulerFlag, u32> {
    #[inline]
    pub unsafe fn from_flag_scheduler_flag(flag: SchedulerFlag) -> Self { Self { mask: flag as u32, _of: PhantomData } }
}

impl Flags<TyperFlag, u8> {
    #[inline]
    pub unsafe fn from_flag_typer_flag(flag: TyperFlag) -> Self { Self { mask: flag as u8, _of: PhantomData } }
}

impl Flags<i32, i32, i32> {
    #[inline]
    pub unsafe fn eq(self, flags: Self) -> bool { self.mask == flags.mask }
}

#[inline]
pub unsafe fn hash_value(flags: Flags<CallDescriptorFlag, u32>) -> usize { flags.mask as usize }

#[inline]
pub unsafe fn bitand_memory_chunk_flag(
    flags1: Flags<MemoryChunkFlag, usize>,
    flags2: Flags<MemoryChunkFlag, usize>,
) -> Flags<MemoryChunkFlag, usize> {
    Flags::with_mask(flags1.mask & flags2.mask)
}

#[inline]
pub unsafe fn bitand_isolate_execution_mode_flag(
    ret: Ptr<FlagsIsolateExecutionModeFlag>,
    flags1: Ptr<FlagsIsolateExecutionModeFlag>,
    flags2: Ptr<FlagsIsolateExecutionModeFlag>,
) {
    *ret.m() = FlagsIsolateExecutionModeFlag::with_mask_isolate_execution_mode_flag(
        flags1.mask.to_value() & flags2.mask.to_value(),
    );
}

#[inline]
pub unsafe fn bitand_isolate_execution_mode_flag_2(
    ret: Ptr<FlagsIsolateExecutionModeFlag>,
    flags: Ptr<FlagsIsolateExecutionModeFlag>,
    flag: IsolateExecutionModeFlag,
) {
    bitand_isolate_execution_mode_flag(
        ret,
        flags,
        Ptr::to(&mut FlagsIsolateExecutionModeFlag::from_flag_isolate_execution_mode_flag(flag)),
    );
}

#[inline]
pub unsafe fn bitor(
    flags1: Flags<MemoryChunkFlag, usize>,
    flags2: Flags<MemoryChunkFlag, usize>,
) -> Flags<MemoryChunkFlag, usize> {
    Flags::with_mask(flags1.mask | flags2.mask)
}
