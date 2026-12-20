// From src/gen/intl-wasm/interface-descriptors.inc

use crate::src::codegen::interface_descriptors::{MAX_TFS_BUILTIN_REGISTER_PARAMS, StaticCallInterfaceDescriptor};

#[cfg(feature = "cctest")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlattenIntoArrayWithMapFnDescriptor {
    pub base: StaticCallInterfaceDescriptor<FlattenIntoArrayWithMapFnDescriptor>,
}

#[cfg(feature = "cctest")]
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FlattenIntoArrayWithMapFnDescriptorParameterIndices {
    __dummy = -1,
    Target,
    Source,
    SourceLength,
    Start,
    Depth,
    Mapfn,
    ThisArgs,
    ParameterCount,
}

#[cfg(feature = "cctest")]
impl FlattenIntoArrayWithMapFnDescriptorParameterIndices {
    pub const Context: Self = Self::ParameterCount;
}

#[cfg(feature = "cctest")]
impl FlattenIntoArrayWithMapFnDescriptor {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: StaticCallInterfaceDescriptor::<Self>::new(Self::key()) } }

    pub const MAX_REGISTER_PARAMS: i32 = MAX_TFS_BUILTIN_REGISTER_PARAMS;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntAddNoThrowDescriptor {
    pub base: StaticCallInterfaceDescriptor<BigIntAddNoThrowDescriptor>,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BigIntAddNoThrowDescriptorParameterIndices {
    __dummy = -1,
    X,
    Y,
    ParameterCount,
}

impl BigIntAddNoThrowDescriptorParameterIndices {
    pub const Context: Self = Self::ParameterCount;
}

impl BigIntAddNoThrowDescriptor {
    pub const MAX_REGISTER_PARAMS: i32 = MAX_TFS_BUILTIN_REGISTER_PARAMS;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntSubtractNoThrowDescriptor {
    pub base: StaticCallInterfaceDescriptor<BigIntSubtractNoThrowDescriptor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntMultiplyNoThrowDescriptor {
    pub base: StaticCallInterfaceDescriptor<BigIntMultiplyNoThrowDescriptor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntDivideNoThrowDescriptor {
    pub base: StaticCallInterfaceDescriptor<BigIntDivideNoThrowDescriptor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntModulusNoThrowDescriptor {
    pub base: StaticCallInterfaceDescriptor<BigIntModulusNoThrowDescriptor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntBitwiseAndNoThrowDescriptor {
    pub base: StaticCallInterfaceDescriptor<BigIntBitwiseAndNoThrowDescriptor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntBitwiseOrNoThrowDescriptor {
    pub base: StaticCallInterfaceDescriptor<BigIntBitwiseOrNoThrowDescriptor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntBitwiseXorNoThrowDescriptor {
    pub base: StaticCallInterfaceDescriptor<BigIntBitwiseXorNoThrowDescriptor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntShiftLeftNoThrowDescriptor {
    pub base: StaticCallInterfaceDescriptor<BigIntShiftLeftNoThrowDescriptor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntShiftRightNoThrowDescriptor {
    pub base: StaticCallInterfaceDescriptor<BigIntShiftRightNoThrowDescriptor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntEqualDescriptor {
    pub base: StaticCallInterfaceDescriptor<BigIntEqualDescriptor>,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BigIntEqualDescriptorParameterIndices {
    __dummy = -1,
    X,
    Y,
    ParameterCount,
}

impl BigIntEqualDescriptorParameterIndices {
    pub const Context: Self = Self::ParameterCount;
}

impl BigIntEqualDescriptor {
    pub const MAX_REGISTER_PARAMS: i32 = MAX_TFS_BUILTIN_REGISTER_PARAMS;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntLessThanDescriptor {
    pub base: StaticCallInterfaceDescriptor<BigIntLessThanDescriptor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntLessThanOrEqualDescriptor {
    pub base: StaticCallInterfaceDescriptor<BigIntLessThanOrEqualDescriptor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntUnaryMinusDescriptor {
    pub base: StaticCallInterfaceDescriptor<BigIntUnaryMinusDescriptor>,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BigIntUnaryMinusDescriptorParameterIndices {
    __dummy = -1,
    Bigint,
    ParameterCount,
}

impl BigIntUnaryMinusDescriptorParameterIndices {
    pub const Context: Self = Self::ParameterCount;
}

impl BigIntUnaryMinusDescriptor {
    pub const MAX_REGISTER_PARAMS: i32 = MAX_TFS_BUILTIN_REGISTER_PARAMS;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToStringDescriptor {
    pub base: StaticCallInterfaceDescriptor<ToStringDescriptor>,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ToStringDescriptorParameterIndices {
    __dummy = -1,
    O,
    ParameterCount,
}

impl ToStringDescriptorParameterIndices {
    pub const Context: Self = Self::ParameterCount;
}

impl ToStringDescriptor {
    pub const MAX_REGISTER_PARAMS: i32 = MAX_TFS_BUILTIN_REGISTER_PARAMS;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToStringConvertSymbolDescriptor {
    pub base: StaticCallInterfaceDescriptor<ToStringConvertSymbolDescriptor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastNewClosureBaselineDescriptor {
    pub base: StaticCallInterfaceDescriptor<FastNewClosureBaselineDescriptor>,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FastNewClosureBaselineDescriptorParameterIndices {
    __dummy = -1,
    SharedFunctionInfo,
    FeedbackCell,
    ParameterCount,
}

impl FastNewClosureBaselineDescriptorParameterIndices {
    pub const Context: Self = Self::ParameterCount;
}

impl FastNewClosureBaselineDescriptor {
    pub const NO_CONTEXT: bool = true;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastNewFunctionContextEvalDescriptor {
    pub base: StaticCallInterfaceDescriptor<FastNewFunctionContextEvalDescriptor>,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FastNewFunctionContextEvalDescriptorParameterIndices {
    __dummy = -1,
    ScopeInfo,
    Slots,
    ParameterCount,
}

impl FastNewFunctionContextEvalDescriptorParameterIndices {
    pub const Context: Self = Self::ParameterCount;
}

impl FastNewFunctionContextEvalDescriptor {
    pub const MAX_REGISTER_PARAMS: i32 = MAX_TFS_BUILTIN_REGISTER_PARAMS;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastNewFunctionContextFunctionDescriptor {
    pub base: StaticCallInterfaceDescriptor<FastNewFunctionContextFunctionDescriptor>,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FastNewFunctionContextFunctionDescriptorParameterIndices {
    __dummy = -1,
    ScopeInfo,
    Slots,
    ParameterCount,
}

impl FastNewFunctionContextFunctionDescriptorParameterIndices {
    pub const Context: Self = Self::ParameterCount;
}

impl FastNewFunctionContextFunctionDescriptor {
    pub const MAX_REGISTER_PARAMS: i32 = MAX_TFS_BUILTIN_REGISTER_PARAMS;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastNewFunctionContextFunctionWithCellsDescriptor {
    pub base: StaticCallInterfaceDescriptor<FastNewFunctionContextFunctionWithCellsDescriptor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateRegExpLiteralDescriptor {
    pub base: StaticCallInterfaceDescriptor<CreateRegExpLiteralDescriptor>,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CreateRegExpLiteralDescriptorParameterIndices {
    __dummy = -1,
    MaybeFeedbackVector,
    Slot,
    Pattern,
    Flags,
    ParameterCount,
}

impl CreateRegExpLiteralDescriptorParameterIndices {
    pub const Context: Self = Self::ParameterCount;
}

impl CreateRegExpLiteralDescriptor {
    pub const MAX_REGISTER_PARAMS: i32 = MAX_TFS_BUILTIN_REGISTER_PARAMS;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateShallowArrayLiteralDescriptor {
    pub base: StaticCallInterfaceDescriptor<CreateShallowArrayLiteralDescriptor>,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CreateShallowArrayLiteralDescriptorParameterIndices {
    __dummy = -1,
    MaybeFeedbackVector,
    Slot,
    ConstantElements,
    Flags,
    ParameterCount,
}

impl CreateShallowArrayLiteralDescriptorParameterIndices {
    pub const Context: Self = Self::ParameterCount;
}

impl CreateShallowArrayLiteralDescriptor {
    pub const MAX_REGISTER_PARAMS: i32 = MAX_TFS_BUILTIN_REGISTER_PARAMS;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateEmptyArrayLiteralDescriptor {
    pub base: StaticCallInterfaceDescriptor<CreateEmptyArrayLiteralDescriptor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateShallowObjectLiteralDescriptor {
    pub base: StaticCallInterfaceDescriptor<CreateShallowObjectLiteralDescriptor>,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CreateShallowObjectLiteralDescriptorParameterIndices {
    __dummy = -1,
    MaybeFeedbackVector,
    Slot,
    Desc,
    Flags,
    ParameterCount,
}

impl CreateShallowObjectLiteralDescriptorParameterIndices {
    pub const Context: Self = Self::ParameterCount;
}

impl CreateShallowObjectLiteralDescriptor {
    pub const MAX_REGISTER_PARAMS: i32 = MAX_TFS_BUILTIN_REGISTER_PARAMS;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateEmptyLiteralObjectDescriptor {
    pub base: StaticCallInterfaceDescriptor<CreateEmptyLiteralObjectDescriptor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToNumericDescriptor {
    pub base: StaticCallInterfaceDescriptor<ToNumericDescriptor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NumberToStringDescriptor {
    pub base: StaticCallInterfaceDescriptor<NumberToStringDescriptor>,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NumberToStringDescriptorParameterIndices {
    __dummy = -1,
    Input,
    ParameterCount,
}

impl NumberToStringDescriptorParameterIndices {
    pub const Context: Self = Self::ParameterCount;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmiToStringDescriptor {
    pub base: StaticCallInterfaceDescriptor<SmiToStringDescriptor>,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SmiToStringDescriptorParameterIndices {
    __dummy = -1,
    Input,
    ParameterCount,
}

impl SmiToStringDescriptorParameterIndices {
    pub const Context: Self = Self::ParameterCount;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Int32ToStringDescriptor {
    pub base: StaticCallInterfaceDescriptor<Int32ToStringDescriptor>,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Int32ToStringDescriptorParameterIndices {
    __dummy = -1,
    Input,
    ParameterCount,
}

impl Int32ToStringDescriptorParameterIndices {
    pub const Context: Self = Self::ParameterCount;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToBooleanDescriptor {
    pub base: StaticCallInterfaceDescriptor<ToBooleanDescriptor>,
}

impl ToBooleanDescriptor {
    pub const NO_CONTEXT: bool = true;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToBooleanForBaselineJumpDescriptor {
    pub base: StaticCallInterfaceDescriptor<ToBooleanForBaselineJumpDescriptor>,
}

impl ToBooleanForBaselineJumpDescriptor {
    pub const NO_CONTEXT: bool = true;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToNameDescriptor {
    pub base: StaticCallInterfaceDescriptor<ToNameDescriptor>,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ToNameDescriptorParameterIndices {
    __dummy = -1,
    Input,
    ParameterCount,
}

impl ToNameDescriptorParameterIndices {
    pub const Context: Self = Self::ParameterCount;
}

impl ToNameDescriptor {
    pub const MAX_REGISTER_PARAMS: i32 = MAX_TFS_BUILTIN_REGISTER_PARAMS;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToObjectDescriptor {
    pub base: StaticCallInterfaceDescriptor<ToObjectDescriptor>,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ToObjectDescriptorParameterIndices {
    __dummy = -1,
    Input,
    ParameterCount,
}

impl ToObjectDescriptorParameterIndices {
    pub const Context: Self = Self::ParameterCount;
}

impl ToObjectDescriptor {
    pub const MAX_REGISTER_PARAMS: i32 = MAX_TFS_BUILTIN_REGISTER_PARAMS;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncBlockCounterDescriptor {
    pub base: StaticCallInterfaceDescriptor<IncBlockCounterDescriptor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetTemplateObjectDescriptor {
    pub base: StaticCallInterfaceDescriptor<GetTemplateObjectDescriptor>,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum GetTemplateObjectDescriptorParameterIndices {
    __dummy = -1,
    Shared,
    Description,
    Slot,
    MaybeFeedbackVector,
    ParameterCount,
}

impl GetTemplateObjectDescriptorParameterIndices {
    pub const Context: Self = Self::ParameterCount;
}

impl GetTemplateObjectDescriptor {
    pub const MAX_REGISTER_PARAMS: i32 = MAX_TFS_BUILTIN_REGISTER_PARAMS;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForInNextDescriptor {
    pub base: StaticCallInterfaceDescriptor<ForInNextDescriptor>,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ForInNextDescriptorParameterIndices {
    __dummy = -1,
    Slot,
    Receiver,
    CacheArray,
    CacheType,
    CacheIndex,
    FeedbackVector,
    ParameterCount,
}

impl ForInNextDescriptorParameterIndices {
    pub const Context: Self = Self::ParameterCount;
}

impl ForInNextDescriptor {
    pub const MAX_REGISTER_PARAMS: i32 = MAX_TFS_BUILTIN_REGISTER_PARAMS;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetImportMetaObjectBaselineDescriptor {
    pub base: StaticCallInterfaceDescriptor<GetImportMetaObjectBaselineDescriptor>,
}

impl GetImportMetaObjectBaselineDescriptor {
    pub const NO_CONTEXT: bool = true;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetIteratorWithFeedbackDescriptor {
    pub base: StaticCallInterfaceDescriptor<GetIteratorWithFeedbackDescriptor>,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum GetIteratorWithFeedbackDescriptorParameterIndices {
    __dummy = -1,
    Receiver,
    LoadSlot,
    CallSlot,
    MaybeFeedbackVector,
    ParameterCount,
}

impl GetIteratorWithFeedbackDescriptorParameterIndices {
    pub const Context: Self = Self::ParameterCount;
}

impl GetIteratorWithFeedbackDescriptor {
    pub const MAX_REGISTER_PARAMS: i32 = MAX_TFS_BUILTIN_REGISTER_PARAMS;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetIteratorBaselineDescriptor {
    pub base: StaticCallInterfaceDescriptor<GetIteratorBaselineDescriptor>,
}

impl GetIteratorBaselineDescriptor {
    pub const NO_CONTEXT: bool = true;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateAsyncFromSyncIteratorBaselineDescriptor {
    pub base: StaticCallInterfaceDescriptor<CreateAsyncFromSyncIteratorBaselineDescriptor>,
}

impl CreateAsyncFromSyncIteratorBaselineDescriptor {
    pub const NO_CONTEXT: bool = true;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForOfNextBaselineDescriptor {
    pub base: StaticCallInterfaceDescriptor<ForOfNextBaselineDescriptor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayDestructureDescriptor {
    pub base: StaticCallInterfaceDescriptor<ArrayDestructureDescriptor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FulfillPromiseDescriptor {
    pub base: StaticCallInterfaceDescriptor<FulfillPromiseDescriptor>,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FulfillPromiseDescriptorParameterIndices {
    __dummy = -1,
    Promise,
    Value,
    ParameterCount,
}

impl FulfillPromiseDescriptorParameterIndices {
    pub const Context: Self = Self::ParameterCount;
}

impl FulfillPromiseDescriptor {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn new() -> Self { Self { base: StaticCallInterfaceDescriptor::<Self>::new(Self::key()) } }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RejectPromiseDescriptor {
    pub base: StaticCallInterfaceDescriptor<RejectPromiseDescriptor>,
}

#[cfg(feature = "builtins")]
impl RejectPromiseDescriptor {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: StaticCallInterfaceDescriptor::<Self>::new(Self::key()) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewSloppyArgumentsElementsDescriptor {
    pub base: StaticCallInterfaceDescriptor<NewSloppyArgumentsElementsDescriptor>,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NewSloppyArgumentsElementsDescriptorParameterIndices {
    __dummy = -1,
    Frame,
    FormalParameterCount,
    ArgumentCount,
    ParameterCount,
}

impl NewSloppyArgumentsElementsDescriptorParameterIndices {
    pub const Context: Self = Self::ParameterCount;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewStrictArgumentsElementsDescriptor {
    pub base: StaticCallInterfaceDescriptor<NewStrictArgumentsElementsDescriptor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewRestArgumentsElementsDescriptor {
    pub base: StaticCallInterfaceDescriptor<NewRestArgumentsElementsDescriptor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastNewSloppyArgumentsDescriptor {
    pub base: StaticCallInterfaceDescriptor<FastNewSloppyArgumentsDescriptor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastNewStrictArgumentsDescriptor {
    pub base: StaticCallInterfaceDescriptor<FastNewStrictArgumentsDescriptor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastNewRestArgumentsDescriptor {
    pub base: StaticCallInterfaceDescriptor<FastNewRestArgumentsDescriptor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadFromContextCellDescriptor {
    pub base: StaticCallInterfaceDescriptor<LoadFromContextCellDescriptor>,
}

impl LoadFromContextCellDescriptor {
    pub const NO_CONTEXT: bool = true;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreCurrentContextElementBaselineDescriptor {
    pub base: StaticCallInterfaceDescriptor<StoreCurrentContextElementBaselineDescriptor>,
}

impl StoreCurrentContextElementBaselineDescriptor {
    pub const NO_CONTEXT: bool = true;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreContextElementBaselineDescriptor {
    pub base: StaticCallInterfaceDescriptor<StoreContextElementBaselineDescriptor>,
}

impl StoreContextElementBaselineDescriptor {
    pub const NO_CONTEXT: bool = true;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DetachContextCellDescriptor {
    pub base: StaticCallInterfaceDescriptor<DetachContextCellDescriptor>,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DetachContextCellDescriptorParameterIndices {
    __dummy = -1,
    TheContext,
    NewValue,
    I,
    ParameterCount,
}

impl DetachContextCellDescriptorParameterIndices {
    pub const Context: Self = Self::ParameterCount;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringIndexOfDescriptor {
    pub base: StaticCallInterfaceDescriptor<StringIndexOfDescriptor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringFastLocaleCompareDescriptor {
    pub base: StaticCallInterfaceDescriptor<StringFastLocaleCompareDescriptor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmInt32ToHeapNumberDescriptor {
    pub base: StaticCallInterfaceDescriptor<WasmInt32ToHeapNumberDescriptor>,
}

impl WasmInt32ToHeapNumberDescriptor {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: StaticCallInterfaceDescriptor::<Self>::new(Self::key()) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTaggedNonSmiToInt32Descriptor {
    pub base: StaticCallInterfaceDescriptor<WasmTaggedNonSmiToInt32Descriptor>,
}

impl WasmTaggedNonSmiToInt32Descriptor {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: StaticCallInterfaceDescriptor::<Self>::new(Self::key()) } }
}

pub trait New: Sized {
    unsafe fn new() -> Self;
}

impl New for WasmTaggedNonSmiToInt32Descriptor {
    #[inline(always)]
    unsafe fn new() -> Self { WasmTaggedNonSmiToInt32Descriptor::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTaggedToFloat64Descriptor {
    pub base: StaticCallInterfaceDescriptor<WasmTaggedToFloat64Descriptor>,
}

impl WasmTaggedToFloat64Descriptor {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: StaticCallInterfaceDescriptor::<Self>::new(Self::key()) } }
}

impl New for WasmTaggedToFloat64Descriptor {
    #[inline(always)]
    unsafe fn new() -> Self { WasmTaggedToFloat64Descriptor::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMemoryGrowDescriptor {
    pub base: StaticCallInterfaceDescriptor<WasmMemoryGrowDescriptor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmInternalFunctionCreateExternalDescriptor {
    pub base: StaticCallInterfaceDescriptor<WasmInternalFunctionCreateExternalDescriptor>,
}

impl WasmInternalFunctionCreateExternalDescriptor {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: StaticCallInterfaceDescriptor::<Self>::new(Self::key()) } }
}

impl New for WasmInternalFunctionCreateExternalDescriptor {
    #[inline(always)]
    unsafe fn new() -> Self { WasmInternalFunctionCreateExternalDescriptor::new() }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmThrowRefDescriptor {
    pub base: StaticCallInterfaceDescriptor<WasmThrowRefDescriptor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRethrowExplicitContextDescriptor {
    pub base: StaticCallInterfaceDescriptor<WasmRethrowExplicitContextDescriptor>,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WasmRethrowExplicitContextDescriptorParameterIndices {
    __dummy = -1,
    Exception,
    ExplicitContext,
    ParameterCount,
}

impl WasmRethrowExplicitContextDescriptorParameterIndices {
    pub const Context: Self = Self::ParameterCount;
}

impl WasmRethrowExplicitContextDescriptor {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: StaticCallInterfaceDescriptor::<Self>::new(Self::key()) } }

    pub const MAX_REGISTER_PARAMS: i32 = MAX_TFS_BUILTIN_REGISTER_PARAMS;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGrowableStackGuardDescriptor {
    pub base: StaticCallInterfaceDescriptor<WasmGrowableStackGuardDescriptor>,
}

impl WasmGrowableStackGuardDescriptor {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: StaticCallInterfaceDescriptor::<Self>::new(Self::key()) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStackGuardDescriptor {
    pub base: StaticCallInterfaceDescriptor<WasmStackGuardDescriptor>,
}

impl WasmStackGuardDescriptor {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: StaticCallInterfaceDescriptor::<Self>::new(Self::key()) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTraceGlobalDescriptor {
    pub base: StaticCallInterfaceDescriptor<WasmTraceGlobalDescriptor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTraceMemoryDescriptor {
    pub base: StaticCallInterfaceDescriptor<WasmTraceMemoryDescriptor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTraceExitDescriptor {
    pub base: StaticCallInterfaceDescriptor<WasmTraceExitDescriptor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmAllocateJSArrayDescriptor {
    pub base: StaticCallInterfaceDescriptor<WasmAllocateJSArrayDescriptor>,
}

impl WasmAllocateJSArrayDescriptor {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: StaticCallInterfaceDescriptor::<Self>::new(Self::key()) } }
}

impl New for WasmAllocateJSArrayDescriptor {
    #[inline(always)]
    unsafe fn new() -> Self { WasmAllocateJSArrayDescriptor::new() }
}
