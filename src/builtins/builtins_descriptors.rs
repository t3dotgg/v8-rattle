// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-descriptors.h

use crate::src::codegen::interface_descriptors::JSTrampolineDescriptorParameterIndices;
use crate::src::common::globals::{kDontAdaptArgumentsSentinel, kJSArgcReceiverSlots};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinArrayIncludesInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_64::ParameterCount as i32
        - kDontAdaptArgumentsSentinel as i32
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_64::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinArrayIndexOfInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_65::ParameterCount as i32
        - kDontAdaptArgumentsSentinel as i32
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_65::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinArrayIteratorPrototypeNextInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_66::ParameterCount as i32 - kJSArgcReceiverSlots
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_66::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinArrayPrototypeEntriesInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_67::ParameterCount as i32 - kJSArgcReceiverSlots
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_67::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinArrayPrototypeKeysInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_68::ParameterCount as i32 - kJSArgcReceiverSlots
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_68::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinArrayPrototypePopInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_69::ParameterCount as i32
        - kDontAdaptArgumentsSentinel as i32
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_69::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinArrayPrototypePushInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_70::ParameterCount as i32
        - kDontAdaptArgumentsSentinel as i32
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_70::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinArrayPrototypeValuesInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_71::ParameterCount as i32 - kJSArgcReceiverSlots
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_71::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinAsyncFromSyncIteratorCloseSyncAndRethrowInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_41::ParameterCount as i32 - (kJSArgcReceiverSlots + 1)
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_41::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinAsyncFromSyncIteratorPrototypeNextInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_72::ParameterCount as i32
        - kDontAdaptArgumentsSentinel as i32
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_72::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinAsyncFromSyncIteratorPrototypeReturnInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_73::ParameterCount as i32
        - kDontAdaptArgumentsSentinel as i32
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_73::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinAsyncFromSyncIteratorPrototypeThrowInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_74::ParameterCount as i32
        - kDontAdaptArgumentsSentinel as i32
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_74::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinAsyncFunctionAwaitRejectClosureInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_42::ParameterCount as i32 - (kJSArgcReceiverSlots + 1)
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_42::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinAsyncFunctionAwaitResolveClosureInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_43::ParameterCount as i32 - (kJSArgcReceiverSlots + 1)
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_43::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinAsyncGeneratorAwaitRejectClosureInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_44::ParameterCount as i32 - (kJSArgcReceiverSlots + 1)
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_44::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinAsyncGeneratorAwaitResolveClosureInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_45::ParameterCount as i32 - (kJSArgcReceiverSlots + 1)
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_45::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinAsyncGeneratorPrototypeNextInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_75::ParameterCount as i32
        - kDontAdaptArgumentsSentinel as i32
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_75::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinAsyncGeneratorPrototypeReturnInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_76::ParameterCount as i32
        - kDontAdaptArgumentsSentinel as i32
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_76::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinAsyncGeneratorPrototypeThrowInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_77::ParameterCount as i32
        - kDontAdaptArgumentsSentinel as i32
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_77::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinAsyncGeneratorReturnClosedRejectClosureInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_46::ParameterCount as i32 - (kJSArgcReceiverSlots + 1)
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_46::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinAsyncGeneratorReturnClosedResolveClosureInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_47::ParameterCount as i32 - (kJSArgcReceiverSlots + 1)
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_47::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinAsyncGeneratorReturnResolveClosureInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_48::ParameterCount as i32 - (kJSArgcReceiverSlots + 1)
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_48::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinAsyncGeneratorYieldWithAwaitResolveClosureInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_49::ParameterCount as i32 - (kJSArgcReceiverSlots + 1)
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_49::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinAsyncIteratorValueUnwrapInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_50::ParameterCount as i32 - (kJSArgcReceiverSlots + 1)
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_50::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinAsyncModuleEvaluateInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_78::ParameterCount as i32
        - kDontAdaptArgumentsSentinel as i32
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_78::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinAtomicsAddInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_2::ParameterCount as i32 - (kJSArgcReceiverSlots + 3)
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_2::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinAtomicsAndInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_3::ParameterCount as i32 - (kJSArgcReceiverSlots + 3)
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_3::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinAtomicsCompareExchangeInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices::ParameterCount as i32 - (kJSArgcReceiverSlots + 4)
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinAtomicsExchangeInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_4::ParameterCount as i32 - (kJSArgcReceiverSlots + 3)
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_4::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinAtomicsLoadInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_20::ParameterCount as i32 - (kJSArgcReceiverSlots + 2)
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_20::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinAtomicsOrInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_5::ParameterCount as i32 - (kJSArgcReceiverSlots + 3)
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_5::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinAtomicsStoreInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_6::ParameterCount as i32 - (kJSArgcReceiverSlots + 3)
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_6::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinAtomicsSubInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_7::ParameterCount as i32 - (kJSArgcReceiverSlots + 3)
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_7::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinAtomicsXorInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_8::ParameterCount as i32 - (kJSArgcReceiverSlots + 3)
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_8::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinDatePrototypeGetDateInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_79::ParameterCount as i32 - kJSArgcReceiverSlots
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_79::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinDatePrototypeGetDayInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_80::ParameterCount as i32 - kJSArgcReceiverSlots
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_80::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinDatePrototypeGetFullYearInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_81::ParameterCount as i32 - kJSArgcReceiverSlots
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_81::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinDatePrototypeGetHoursInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_82::ParameterCount as i32 - kJSArgcReceiverSlots
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_82::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinDatePrototypeGetMillisecondsInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_83::ParameterCount as i32 - kJSArgcReceiverSlots
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_83::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinDatePrototypeGetMinutesInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_84::ParameterCount as i32 - kJSArgcReceiverSlots
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_84::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinDatePrototypeGetMonthInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_85::ParameterCount as i32 - kJSArgcReceiverSlots
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_85::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinDatePrototypeGetSecondsInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_86::ParameterCount as i32 - kJSArgcReceiverSlots
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_86::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinDatePrototypeGetTimeInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_87::ParameterCount as i32 - kJSArgcReceiverSlots
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_87::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinDatePrototypeGetTimezoneOffsetInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_88::ParameterCount as i32 - kJSArgcReceiverSlots
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_88::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinDatePrototypeGetUTCDateInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_89::ParameterCount as i32 - kJSArgcReceiverSlots
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_89::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinDatePrototypeGetUTCDayInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_90::ParameterCount as i32 - kJSArgcReceiverSlots
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_90::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinDatePrototypeGetUTCFullYearInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_91::ParameterCount as i32 - kJSArgcReceiverSlots
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_91::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinDatePrototypeGetUTCHoursInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_92::ParameterCount as i32 - kJSArgcReceiverSlots
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_92::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinDatePrototypeGetUTCMillisecondsInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_93::ParameterCount as i32 - kJSArgcReceiverSlots
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_93::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinDatePrototypeGetUTCMinutesInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_94::ParameterCount as i32 - kJSArgcReceiverSlots
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_94::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinDatePrototypeGetUTCMonthInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_95::ParameterCount as i32 - kJSArgcReceiverSlots
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_95::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinDatePrototypeGetUTCSecondsInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_96::ParameterCount as i32 - kJSArgcReceiverSlots
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_96::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinDatePrototypeToPrimitiveInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_22::ParameterCount as i32 - (kJSArgcReceiverSlots + 1)
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_22::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinDatePrototypeValueOfInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_97::ParameterCount as i32 - kJSArgcReceiverSlots
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_97::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinDebugBreakTrampolineInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_21::ParameterCount as i32
        - kDontAdaptArgumentsSentinel as i32
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_21::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinGeneratorPrototypeNextInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_98::ParameterCount as i32
        - kDontAdaptArgumentsSentinel as i32
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_98::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinGeneratorPrototypeReturnInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_99::ParameterCount as i32
        - kDontAdaptArgumentsSentinel as i32
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_99::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinGeneratorPrototypeThrowInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_100::ParameterCount as i32
        - kDontAdaptArgumentsSentinel as i32
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_100::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinGlobalIsFiniteInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_51::ParameterCount as i32 - (kJSArgcReceiverSlots + 1)
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_51::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinGlobalIsNaNInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_52::ParameterCount as i32 - (kJSArgcReceiverSlots + 1)
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_52::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinGlobalQueueMicrotaskInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_53::ParameterCount as i32 - (kJSArgcReceiverSlots + 1)
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_53::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinListFormatPrototypeFormatToPartsInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_101::ParameterCount as i32
        - kDontAdaptArgumentsSentinel as i32
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_101::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinListFormatPrototypeFormatInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_102::ParameterCount as i32
        - kDontAdaptArgumentsSentinel as i32
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_102::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinMapConstructorInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_54::ParameterCount as i32
        - kDontAdaptArgumentsSentinel as i32
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_54::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinMapIteratorPrototypeNextInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_103::ParameterCount as i32 - kJSArgcReceiverSlots
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_103::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinMapPrototypeDeleteInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_23::ParameterCount as i32 - (kJSArgcReceiverSlots + 1)
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_23::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinMapPrototypeEntriesInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_104::ParameterCount as i32 - kJSArgcReceiverSlots
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_104::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinMapPrototypeForEachInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_105::ParameterCount as i32
        - kDontAdaptArgumentsSentinel as i32
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_105::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinMapPrototypeGetOrInsertComputedInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_10::ParameterCount as i32 - (kJSArgcReceiverSlots + 2)
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_10::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinMapPrototypeGetOrInsertInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_11::ParameterCount as i32 - (kJSArgcReceiverSlots + 2)
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_11::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinMapPrototypeGetSizeInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_106::ParameterCount as i32 - kJSArgcReceiverSlots
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_106::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinMapPrototypeGetInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_24::ParameterCount as i32 - (kJSArgcReceiverSlots + 1)
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_24::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinMapPrototypeHasInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_25::ParameterCount as i32 - (kJSArgcReceiverSlots + 1)
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_25::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinMapPrototypeKeysInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_107::ParameterCount as i32 - kJSArgcReceiverSlots
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_107::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinMapPrototypeSetInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_12::ParameterCount as i32 - (kJSArgcReceiverSlots + 2)
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_12::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinMapPrototypeValuesInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_108::ParameterCount as i32 - kJSArgcReceiverSlots
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_108::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinObjectAssignInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_109::ParameterCount as i32
        - kDontAdaptArgumentsSentinel as i32
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_109::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinObjectCreateInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_110::ParameterCount as i32
        - kDontAdaptArgumentsSentinel as i32
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_110::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinObjectEntriesInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_55::ParameterCount as i32 - (kJSArgcReceiverSlots + 1)
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_55::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinObjectGetOwnPropertyDescriptorInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_111::ParameterCount as i32
        - kDontAdaptArgumentsSentinel as i32
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_111::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinObjectGetOwnPropertyNamesInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_56::ParameterCount as i32 - (kJSArgcReceiverSlots + 1)
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_56::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinObjectHasOwnInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_9::ParameterCount as i32 - (kJSArgcReceiverSlots + 2)
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_9::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinObjectIsInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_26::ParameterCount as i32 - (kJSArgcReceiverSlots + 2)
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_26::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinObjectKeysInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_57::ParameterCount as i32 - (kJSArgcReceiverSlots + 1)
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_57::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinObjectPrototypeHasOwnPropertyInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_27::ParameterCount as i32 - (kJSArgcReceiverSlots + 1)
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_27::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinObjectPrototypeIsPrototypeOfInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_28::ParameterCount as i32 - (kJSArgcReceiverSlots + 1)
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_28::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinObjectValuesInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_58::ParameterCount as i32 - (kJSArgcReceiverSlots + 1)
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_58::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinRegExpConstructorInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_13::ParameterCount as i32 - (kJSArgcReceiverSlots + 2)
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_13::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinRegExpPrototypeCompileInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_14::ParameterCount as i32 - (kJSArgcReceiverSlots + 2)
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_14::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinReturnReceiverInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_126::ParameterCount as i32 - kJSArgcReceiverSlots
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_126::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinSetConstructorInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_59::ParameterCount as i32
        - kDontAdaptArgumentsSentinel as i32
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_59::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinSetIteratorPrototypeNextInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_112::ParameterCount as i32 - kJSArgcReceiverSlots
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_112::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinSetPrototypeAddInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_29::ParameterCount as i32 - (kJSArgcReceiverSlots + 1)
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_29::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinSetPrototypeDeleteInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_30::ParameterCount as i32 - (kJSArgcReceiverSlots + 1)
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_30::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinSetPrototypeEntriesInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_113::ParameterCount as i32 - kJSArgcReceiverSlots
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_113::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinSetPrototypeForEachInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_114::ParameterCount as i32
        - kDontAdaptArgumentsSentinel as i32
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_114::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinSetPrototypeGetSizeInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_115::ParameterCount as i32 - kJSArgcReceiverSlots
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_115::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinSetPrototypeHasInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_31::ParameterCount as i32 - (kJSArgcReceiverSlots + 1)
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_31::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinSetPrototypeValuesInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_116::ParameterCount as i32 - kJSArgcReceiverSlots
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_116::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinShadowRealmImportValueFulfilledInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_60::ParameterCount as i32 - (kJSArgcReceiverSlots + 1)
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_60::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinShadowRealmImportValueRejectedInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_61::ParameterCount as i32 - (kJSArgcReceiverSlots + 1)
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_61::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinShadowRealmPrototypeImportValueInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_15::ParameterCount as i32 - (kJSArgcReceiverSlots + 2)
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_15::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinStringFromCharCodeInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_117::ParameterCount as i32
        - kDontAdaptArgumentsSentinel as i32
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_117::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinStringPrototypeMatchAllInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_32::ParameterCount as i32 - (kJSArgcReceiverSlots + 1)
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_32::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinStringPrototypeReplaceInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_16::ParameterCount as i32 - (kJSArgcReceiverSlots + 2)
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_16::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinStringPrototypeSplitInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_118::ParameterCount as i32
        - kDontAdaptArgumentsSentinel as i32
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_118::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinStringPrototypeToLocaleLowerCaseInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_119::ParameterCount as i32
        - kDontAdaptArgumentsSentinel as i32
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_119::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinStringPrototypeToLowerCaseIntlInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_120::ParameterCount as i32 - kJSArgcReceiverSlots
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_120::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinTypedArrayBaseConstructorInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_127::ParameterCount as i32 - kJSArgcReceiverSlots
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_127::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinTypedArrayConstructorInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_33::ParameterCount as i32
        - kDontAdaptArgumentsSentinel as i32
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_33::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinTypedArrayPrototypeByteLengthInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_121::ParameterCount as i32 - kJSArgcReceiverSlots
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_121::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinTypedArrayPrototypeByteOffsetInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_122::ParameterCount as i32 - kJSArgcReceiverSlots
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_122::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinTypedArrayPrototypeLengthInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_123::ParameterCount as i32 - kJSArgcReceiverSlots
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_123::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinTypedArrayPrototypeMapInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_124::ParameterCount as i32
        - kDontAdaptArgumentsSentinel as i32
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_124::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinTypedArrayPrototypeToStringTagInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_128::ParameterCount as i32 - kJSArgcReceiverSlots
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_128::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinWasmConstructorWrapperInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_34::ParameterCount as i32
        - kDontAdaptArgumentsSentinel as i32
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_34::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinWasmMethodWrapperInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_125::ParameterCount as i32
        - kDontAdaptArgumentsSentinel as i32
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_125::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinWeakMapConstructorInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_62::ParameterCount as i32
        - kDontAdaptArgumentsSentinel as i32
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_62::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinWeakMapPrototypeDeleteInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_35::ParameterCount as i32 - (kJSArgcReceiverSlots + 1)
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_35::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinWeakMapPrototypeGetOrInsertComputedInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_17::ParameterCount as i32 - (kJSArgcReceiverSlots + 2)
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_17::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinWeakMapPrototypeGetOrInsertInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_18::ParameterCount as i32 - (kJSArgcReceiverSlots + 2)
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_18::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinWeakMapPrototypeGetInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_36::ParameterCount as i32 - (kJSArgcReceiverSlots + 1)
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_36::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinWeakMapPrototypeHasInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_37::ParameterCount as i32 - (kJSArgcReceiverSlots + 1)
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_37::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinWeakMapPrototypeSetInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_19::ParameterCount as i32 - (kJSArgcReceiverSlots + 2)
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_19::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinWeakSetConstructorInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_63::ParameterCount as i32
        - kDontAdaptArgumentsSentinel as i32
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_63::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinWeakSetPrototypeAddInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_38::ParameterCount as i32 - (kJSArgcReceiverSlots + 1)
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_38::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinWeakSetPrototypeDeleteInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_39::ParameterCount as i32 - (kJSArgcReceiverSlots + 1)
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_39::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinWeakSetPrototypeHasInterfaceDescriptor {
    pub _empty: u8,
}
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_40::ParameterCount as i32 - (kJSArgcReceiverSlots + 1)
        == JSTrampolineDescriptorParameterIndices::ParameterCount as i32,
    "Interface descriptors for JS builtins must be compatible with the general JS calling convention"
);
const _: () = assert!(
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_40::JSTarget as i32 == -1,
    "Unexpected kJSTarget index value"
);

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_64 {
    JSTarget = -1,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_65 {
    JSTarget = -1,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_66 {
    JSTarget = -1,
    Receiver,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_67 {
    JSTarget = -1,
    Receiver,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_68 {
    JSTarget = -1,
    Receiver,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_69 {
    JSTarget = -1,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_70 {
    JSTarget = -1,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_71 {
    JSTarget = -1,
    Receiver,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_41 {
    JSTarget = -1,
    Receiver,
    Error,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_72 {
    JSTarget = -1,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_73 {
    JSTarget = -1,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_74 {
    JSTarget = -1,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_42 {
    JSTarget = -1,
    Receiver,
    SentError,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_43 {
    JSTarget = -1,
    Receiver,
    SentValue,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_44 {
    JSTarget = -1,
    Receiver,
    Value,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_45 {
    JSTarget = -1,
    Receiver,
    Value,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_75 {
    JSTarget = -1,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_76 {
    JSTarget = -1,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_77 {
    JSTarget = -1,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_46 {
    JSTarget = -1,
    Receiver,
    Value,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_47 {
    JSTarget = -1,
    Receiver,
    Value,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_48 {
    JSTarget = -1,
    Receiver,
    Value,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_49 {
    JSTarget = -1,
    Receiver,
    Value,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_50 {
    JSTarget = -1,
    Receiver,
    Value,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_78 {
    JSTarget = -1,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_2 {
    JSTarget = -1,
    Receiver,
    Array,
    Index,
    Value,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_3 {
    JSTarget = -1,
    Receiver,
    Array,
    Index,
    Value,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices {
    JSTarget = -1,
    Receiver,
    Array,
    Index,
    OldValue,
    NewValue,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_4 {
    JSTarget = -1,
    Receiver,
    Array,
    Index,
    Value,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_20 {
    JSTarget = -1,
    Receiver,
    Array,
    Index,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_5 {
    JSTarget = -1,
    Receiver,
    Array,
    Index,
    Value,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_6 {
    JSTarget = -1,
    Receiver,
    Array,
    Index,
    Value,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_7 {
    JSTarget = -1,
    Receiver,
    Array,
    Index,
    Value,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_8 {
    JSTarget = -1,
    Receiver,
    Array,
    Index,
    Value,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_79 {
    JSTarget = -1,
    Receiver,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_80 {
    JSTarget = -1,
    Receiver,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_81 {
    JSTarget = -1,
    Receiver,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_82 {
    JSTarget = -1,
    Receiver,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_83 {
    JSTarget = -1,
    Receiver,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_84 {
    JSTarget = -1,
    Receiver,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_85 {
    JSTarget = -1,
    Receiver,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_86 {
    JSTarget = -1,
    Receiver,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_87 {
    JSTarget = -1,
    Receiver,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_88 {
    JSTarget = -1,
    Receiver,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_89 {
    JSTarget = -1,
    Receiver,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_90 {
    JSTarget = -1,
    Receiver,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_91 {
    JSTarget = -1,
    Receiver,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_92 {
    JSTarget = -1,
    Receiver,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_93 {
    JSTarget = -1,
    Receiver,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_94 {
    JSTarget = -1,
    Receiver,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_95 {
    JSTarget = -1,
    Receiver,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_96 {
    JSTarget = -1,
    Receiver,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_22 {
    JSTarget = -1,
    Receiver,
    Hint,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_97 {
    JSTarget = -1,
    Receiver,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_21 {
    JSTarget = -1,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_98 {
    JSTarget = -1,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_99 {
    JSTarget = -1,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_100 {
    JSTarget = -1,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_51 {
    JSTarget = -1,
    Receiver,
    Number,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_52 {
    JSTarget = -1,
    Receiver,
    Number,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_53 {
    JSTarget = -1,
    Receiver,
    Callback,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_101 {
    JSTarget = -1,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_102 {
    JSTarget = -1,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_54 {
    JSTarget = -1,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_103 {
    JSTarget = -1,
    Receiver,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_23 {
    JSTarget = -1,
    Receiver,
    Key,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_104 {
    JSTarget = -1,
    Receiver,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_105 {
    JSTarget = -1,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_10 {
    JSTarget = -1,
    Receiver,
    Key,
    Callbackfn,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_11 {
    JSTarget = -1,
    Receiver,
    Key,
    Value,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_106 {
    JSTarget = -1,
    Receiver,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_24 {
    JSTarget = -1,
    Receiver,
    Key,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_25 {
    JSTarget = -1,
    Receiver,
    Key,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_107 {
    JSTarget = -1,
    Receiver,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_12 {
    JSTarget = -1,
    Receiver,
    Key,
    Value,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_108 {
    JSTarget = -1,
    Receiver,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_109 {
    JSTarget = -1,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_110 {
    JSTarget = -1,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_55 {
    JSTarget = -1,
    Receiver,
    Object,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_111 {
    JSTarget = -1,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_56 {
    JSTarget = -1,
    Receiver,
    Object,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_9 {
    JSTarget = -1,
    Receiver,
    Object,
    Key,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_26 {
    JSTarget = -1,
    Receiver,
    Left,
    Right,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_57 {
    JSTarget = -1,
    Receiver,
    Object,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_27 {
    JSTarget = -1,
    Receiver,
    Key,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_28 {
    JSTarget = -1,
    Receiver,
    Value,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_58 {
    JSTarget = -1,
    Receiver,
    Object,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_13 {
    JSTarget = -1,
    Receiver,
    Pattern,
    Flags,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_14 {
    JSTarget = -1,
    Receiver,
    Pattern,
    Flags,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_126 {
    JSTarget = -1,
    Receiver,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_59 {
    JSTarget = -1,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_112 {
    JSTarget = -1,
    Receiver,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_29 {
    JSTarget = -1,
    Receiver,
    Key,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_30 {
    JSTarget = -1,
    Receiver,
    Key,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_113 {
    JSTarget = -1,
    Receiver,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_114 {
    JSTarget = -1,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_115 {
    JSTarget = -1,
    Receiver,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_31 {
    JSTarget = -1,
    Receiver,
    Key,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_116 {
    JSTarget = -1,
    Receiver,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_60 {
    JSTarget = -1,
    Receiver,
    Exports,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_61 {
    JSTarget = -1,
    Receiver,
    Exception,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_15 {
    JSTarget = -1,
    Receiver,
    Specifier,
    ExportName,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_117 {
    JSTarget = -1,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_32 {
    JSTarget = -1,
    Receiver,
    Regexp,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_16 {
    JSTarget = -1,
    Receiver,
    Search,
    Replace,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_118 {
    JSTarget = -1,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_119 {
    JSTarget = -1,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_120 {
    JSTarget = -1,
    Receiver,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_127 {
    JSTarget = -1,
    Receiver,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_33 {
    JSTarget = -1,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_121 {
    JSTarget = -1,
    Receiver,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_122 {
    JSTarget = -1,
    Receiver,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_123 {
    JSTarget = -1,
    Receiver,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_124 {
    JSTarget = -1,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_128 {
    JSTarget = -1,
    Receiver,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_34 {
    JSTarget = -1,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_125 {
    JSTarget = -1,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_62 {
    JSTarget = -1,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_35 {
    JSTarget = -1,
    Receiver,
    Key,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_17 {
    JSTarget = -1,
    Receiver,
    Key,
    Callbackfn,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_18 {
    JSTarget = -1,
    Receiver,
    Key,
    Value,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_36 {
    JSTarget = -1,
    Receiver,
    Key,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_37 {
    JSTarget = -1,
    Receiver,
    Key,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_19 {
    JSTarget = -1,
    Receiver,
    Key,
    Value,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_63 {
    JSTarget = -1,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_38 {
    JSTarget = -1,
    Receiver,
    Value,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_39 {
    JSTarget = -1,
    Receiver,
    Value,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinArrayIncludesInterfaceDescriptorParameterIndices_40 {
    JSTarget = -1,
    Receiver,
    Key,
    JSNewTarget,
    JSActualArgumentsCount,
    JSDispatchHandle,
    Context,
    ParameterCount,
}
