// From src/gen/intl-wasm/interface-descriptors.inc

use crate::src::codegen::interface_descriptors::{MAX_TFS_BUILTIN_REGISTER_PARAMS, StaticCallInterfaceDescriptor};
use crate::src::compiler::turboshaft::wasm_wrappers::New;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

#[cfg(feature = "cctest")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlattenIntoArrayWithMapFnDescriptor {
    pub base: StaticCallInterfaceDescriptor<FlattenIntoArrayWithMapFnDescriptor>,
}

#[cfg(feature = "cctest")]
rt::derives!(FlattenIntoArrayWithMapFnDescriptor, base: StaticCallInterfaceDescriptor<FlattenIntoArrayWithMapFnDescriptor>);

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
    pub const CONTEXT: Self = Self::ParameterCount;
}

#[cfg(feature = "cctest")]
impl FlattenIntoArrayWithMapFnDescriptor {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: StaticCallInterfaceDescriptor::new(Self::key()) } }

    pub const MAX_REGISTER_PARAMS: i32 = MAX_TFS_BUILTIN_REGISTER_PARAMS;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntAddNoThrowDescriptor {
    pub base: StaticCallInterfaceDescriptor<BigIntAddNoThrowDescriptor>,
}

rt::derives!(BigIntAddNoThrowDescriptor, base: StaticCallInterfaceDescriptor<BigIntAddNoThrowDescriptor>);

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BigIntAddNoThrowDescriptorParameterIndices {
    __dummy = -1,
    X,
    Y,
    ParameterCount,
}

impl BigIntAddNoThrowDescriptorParameterIndices {
    pub const CONTEXT: Self = Self::ParameterCount;
}

impl BigIntAddNoThrowDescriptor {
    pub const MAX_REGISTER_PARAMS: i32 = MAX_TFS_BUILTIN_REGISTER_PARAMS;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntSubtractNoThrowDescriptor {
    pub base: StaticCallInterfaceDescriptor<BigIntSubtractNoThrowDescriptor>,
}

rt::derives!(BigIntSubtractNoThrowDescriptor, base: StaticCallInterfaceDescriptor<BigIntSubtractNoThrowDescriptor>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntMultiplyNoThrowDescriptor {
    pub base: StaticCallInterfaceDescriptor<BigIntMultiplyNoThrowDescriptor>,
}

rt::derives!(BigIntMultiplyNoThrowDescriptor, base: StaticCallInterfaceDescriptor<BigIntMultiplyNoThrowDescriptor>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntDivideNoThrowDescriptor {
    pub base: StaticCallInterfaceDescriptor<BigIntDivideNoThrowDescriptor>,
}

rt::derives!(BigIntDivideNoThrowDescriptor, base: StaticCallInterfaceDescriptor<BigIntDivideNoThrowDescriptor>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntModulusNoThrowDescriptor {
    pub base: StaticCallInterfaceDescriptor<BigIntModulusNoThrowDescriptor>,
}

rt::derives!(BigIntModulusNoThrowDescriptor, base: StaticCallInterfaceDescriptor<BigIntModulusNoThrowDescriptor>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntBitwiseAndNoThrowDescriptor {
    pub base: StaticCallInterfaceDescriptor<BigIntBitwiseAndNoThrowDescriptor>,
}

rt::derives!(BigIntBitwiseAndNoThrowDescriptor, base: StaticCallInterfaceDescriptor<BigIntBitwiseAndNoThrowDescriptor>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntBitwiseOrNoThrowDescriptor {
    pub base: StaticCallInterfaceDescriptor<BigIntBitwiseOrNoThrowDescriptor>,
}

rt::derives!(BigIntBitwiseOrNoThrowDescriptor, base: StaticCallInterfaceDescriptor<BigIntBitwiseOrNoThrowDescriptor>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntBitwiseXorNoThrowDescriptor {
    pub base: StaticCallInterfaceDescriptor<BigIntBitwiseXorNoThrowDescriptor>,
}

rt::derives!(BigIntBitwiseXorNoThrowDescriptor, base: StaticCallInterfaceDescriptor<BigIntBitwiseXorNoThrowDescriptor>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntShiftLeftNoThrowDescriptor {
    pub base: StaticCallInterfaceDescriptor<BigIntShiftLeftNoThrowDescriptor>,
}

rt::derives!(BigIntShiftLeftNoThrowDescriptor, base: StaticCallInterfaceDescriptor<BigIntShiftLeftNoThrowDescriptor>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntShiftRightNoThrowDescriptor {
    pub base: StaticCallInterfaceDescriptor<BigIntShiftRightNoThrowDescriptor>,
}

rt::derives!(BigIntShiftRightNoThrowDescriptor, base: StaticCallInterfaceDescriptor<BigIntShiftRightNoThrowDescriptor>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntEqualDescriptor {
    pub base: StaticCallInterfaceDescriptor<BigIntEqualDescriptor>,
}

rt::derives!(BigIntEqualDescriptor, base: StaticCallInterfaceDescriptor<BigIntEqualDescriptor>);

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BigIntEqualDescriptorParameterIndices {
    __dummy = -1,
    X,
    Y,
    ParameterCount,
}

impl BigIntEqualDescriptorParameterIndices {
    pub const CONTEXT: Self = Self::ParameterCount;
}

impl BigIntEqualDescriptor {
    pub const MAX_REGISTER_PARAMS: i32 = MAX_TFS_BUILTIN_REGISTER_PARAMS;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntLessThanDescriptor {
    pub base: StaticCallInterfaceDescriptor<BigIntLessThanDescriptor>,
}

rt::derives!(BigIntLessThanDescriptor, base: StaticCallInterfaceDescriptor<BigIntLessThanDescriptor>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntLessThanOrEqualDescriptor {
    pub base: StaticCallInterfaceDescriptor<BigIntLessThanOrEqualDescriptor>,
}

rt::derives!(BigIntLessThanOrEqualDescriptor, base: StaticCallInterfaceDescriptor<BigIntLessThanOrEqualDescriptor>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntUnaryMinusDescriptor {
    pub base: StaticCallInterfaceDescriptor<BigIntUnaryMinusDescriptor>,
}

rt::derives!(BigIntUnaryMinusDescriptor, base: StaticCallInterfaceDescriptor<BigIntUnaryMinusDescriptor>);

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BigIntUnaryMinusDescriptorParameterIndices {
    __dummy = -1,
    Bigint,
    ParameterCount,
}

impl BigIntUnaryMinusDescriptorParameterIndices {
    pub const CONTEXT: Self = Self::ParameterCount;
}

impl BigIntUnaryMinusDescriptor {
    pub const MAX_REGISTER_PARAMS: i32 = MAX_TFS_BUILTIN_REGISTER_PARAMS;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToStringDescriptor {
    pub base: StaticCallInterfaceDescriptor<ToStringDescriptor>,
}

rt::derives!(ToStringDescriptor, base: StaticCallInterfaceDescriptor<ToStringDescriptor>);

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ToStringDescriptorParameterIndices {
    __dummy = -1,
    O,
    ParameterCount,
}

impl ToStringDescriptorParameterIndices {
    pub const CONTEXT: Self = Self::ParameterCount;
}

impl ToStringDescriptor {
    pub const MAX_REGISTER_PARAMS: i32 = MAX_TFS_BUILTIN_REGISTER_PARAMS;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToStringConvertSymbolDescriptor {
    pub base: StaticCallInterfaceDescriptor<ToStringConvertSymbolDescriptor>,
}

rt::derives!(ToStringConvertSymbolDescriptor, base: StaticCallInterfaceDescriptor<ToStringConvertSymbolDescriptor>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastNewClosureBaselineDescriptor {
    pub base: StaticCallInterfaceDescriptor<FastNewClosureBaselineDescriptor>,
}

rt::derives!(FastNewClosureBaselineDescriptor, base: StaticCallInterfaceDescriptor<FastNewClosureBaselineDescriptor>);

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FastNewClosureBaselineDescriptorParameterIndices {
    __dummy = -1,
    SharedFunctionInfo,
    FeedbackCell,
    ParameterCount,
}

impl FastNewClosureBaselineDescriptorParameterIndices {
    pub const CONTEXT: Self = Self::ParameterCount;
}

impl FastNewClosureBaselineDescriptor {
    pub const NO_CONTEXT: bool = true;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastNewFunctionContextEvalDescriptor {
    pub base: StaticCallInterfaceDescriptor<FastNewFunctionContextEvalDescriptor>,
}

rt::derives!(FastNewFunctionContextEvalDescriptor, base: StaticCallInterfaceDescriptor<FastNewFunctionContextEvalDescriptor>);

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FastNewFunctionContextEvalDescriptorParameterIndices {
    __dummy = -1,
    ScopeInfo,
    Slots,
    ParameterCount,
}

impl FastNewFunctionContextEvalDescriptorParameterIndices {
    pub const CONTEXT: Self = Self::ParameterCount;
}

impl FastNewFunctionContextEvalDescriptor {
    pub const MAX_REGISTER_PARAMS: i32 = MAX_TFS_BUILTIN_REGISTER_PARAMS;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastNewFunctionContextFunctionDescriptor {
    pub base: StaticCallInterfaceDescriptor<FastNewFunctionContextFunctionDescriptor>,
}

rt::derives!(FastNewFunctionContextFunctionDescriptor, base: StaticCallInterfaceDescriptor<FastNewFunctionContextFunctionDescriptor>);

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FastNewFunctionContextFunctionDescriptorParameterIndices {
    __dummy = -1,
    ScopeInfo,
    Slots,
    ParameterCount,
}

impl FastNewFunctionContextFunctionDescriptorParameterIndices {
    pub const CONTEXT: Self = Self::ParameterCount;
}

impl FastNewFunctionContextFunctionDescriptor {
    pub const MAX_REGISTER_PARAMS: i32 = MAX_TFS_BUILTIN_REGISTER_PARAMS;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastNewFunctionContextFunctionWithCellsDescriptor {
    pub base: StaticCallInterfaceDescriptor<FastNewFunctionContextFunctionWithCellsDescriptor>,
}

rt::derives!(FastNewFunctionContextFunctionWithCellsDescriptor, base: StaticCallInterfaceDescriptor<FastNewFunctionContextFunctionWithCellsDescriptor>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateRegExpLiteralDescriptor {
    pub base: StaticCallInterfaceDescriptor<CreateRegExpLiteralDescriptor>,
}

rt::derives!(CreateRegExpLiteralDescriptor, base: StaticCallInterfaceDescriptor<CreateRegExpLiteralDescriptor>);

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
    pub const CONTEXT: Self = Self::ParameterCount;
}

impl CreateRegExpLiteralDescriptor {
    pub const MAX_REGISTER_PARAMS: i32 = MAX_TFS_BUILTIN_REGISTER_PARAMS;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateShallowArrayLiteralDescriptor {
    pub base: StaticCallInterfaceDescriptor<CreateShallowArrayLiteralDescriptor>,
}

rt::derives!(CreateShallowArrayLiteralDescriptor, base: StaticCallInterfaceDescriptor<CreateShallowArrayLiteralDescriptor>);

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
    pub const CONTEXT: Self = Self::ParameterCount;
}

impl CreateShallowArrayLiteralDescriptor {
    pub const MAX_REGISTER_PARAMS: i32 = MAX_TFS_BUILTIN_REGISTER_PARAMS;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateEmptyArrayLiteralDescriptor {
    pub base: StaticCallInterfaceDescriptor<CreateEmptyArrayLiteralDescriptor>,
}

rt::derives!(CreateEmptyArrayLiteralDescriptor, base: StaticCallInterfaceDescriptor<CreateEmptyArrayLiteralDescriptor>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateShallowObjectLiteralDescriptor {
    pub base: StaticCallInterfaceDescriptor<CreateShallowObjectLiteralDescriptor>,
}

rt::derives!(CreateShallowObjectLiteralDescriptor, base: StaticCallInterfaceDescriptor<CreateShallowObjectLiteralDescriptor>);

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
    pub const CONTEXT: Self = Self::ParameterCount;
}

impl CreateShallowObjectLiteralDescriptor {
    pub const MAX_REGISTER_PARAMS: i32 = MAX_TFS_BUILTIN_REGISTER_PARAMS;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateEmptyLiteralObjectDescriptor {
    pub base: StaticCallInterfaceDescriptor<CreateEmptyLiteralObjectDescriptor>,
}

rt::derives!(CreateEmptyLiteralObjectDescriptor, base: StaticCallInterfaceDescriptor<CreateEmptyLiteralObjectDescriptor>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToNumericDescriptor {
    pub base: StaticCallInterfaceDescriptor<ToNumericDescriptor>,
}

rt::derives!(ToNumericDescriptor, base: StaticCallInterfaceDescriptor<ToNumericDescriptor>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NumberToStringDescriptor {
    pub base: StaticCallInterfaceDescriptor<NumberToStringDescriptor>,
}

rt::derives!(NumberToStringDescriptor, base: StaticCallInterfaceDescriptor<NumberToStringDescriptor>);

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NumberToStringDescriptorParameterIndices {
    __dummy = -1,
    Input,
    ParameterCount,
}

impl NumberToStringDescriptorParameterIndices {
    pub const CONTEXT: Self = Self::ParameterCount;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmiToStringDescriptor {
    pub base: StaticCallInterfaceDescriptor<SmiToStringDescriptor>,
}

rt::derives!(SmiToStringDescriptor, base: StaticCallInterfaceDescriptor<SmiToStringDescriptor>);

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SmiToStringDescriptorParameterIndices {
    __dummy = -1,
    Input,
    ParameterCount,
}

impl SmiToStringDescriptorParameterIndices {
    pub const CONTEXT: Self = Self::ParameterCount;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Int32ToStringDescriptor {
    pub base: StaticCallInterfaceDescriptor<Int32ToStringDescriptor>,
}

rt::derives!(Int32ToStringDescriptor, base: StaticCallInterfaceDescriptor<Int32ToStringDescriptor>);

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Int32ToStringDescriptorParameterIndices {
    __dummy = -1,
    Input,
    ParameterCount,
}

impl Int32ToStringDescriptorParameterIndices {
    pub const CONTEXT: Self = Self::ParameterCount;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToBooleanDescriptor {
    pub base: StaticCallInterfaceDescriptor<ToBooleanDescriptor>,
}

rt::derives!(ToBooleanDescriptor, base: StaticCallInterfaceDescriptor<ToBooleanDescriptor>);

impl ToBooleanDescriptor {
    pub const NO_CONTEXT: bool = true;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToBooleanForBaselineJumpDescriptor {
    pub base: StaticCallInterfaceDescriptor<ToBooleanForBaselineJumpDescriptor>,
}

rt::derives!(ToBooleanForBaselineJumpDescriptor, base: StaticCallInterfaceDescriptor<ToBooleanForBaselineJumpDescriptor>);

impl ToBooleanForBaselineJumpDescriptor {
    pub const NO_CONTEXT: bool = true;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToNameDescriptor {
    pub base: StaticCallInterfaceDescriptor<ToNameDescriptor>,
}

rt::derives!(ToNameDescriptor, base: StaticCallInterfaceDescriptor<ToNameDescriptor>);

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ToNameDescriptorParameterIndices {
    __dummy = -1,
    Input,
    ParameterCount,
}

impl ToNameDescriptorParameterIndices {
    pub const CONTEXT: Self = Self::ParameterCount;
}

impl ToNameDescriptor {
    pub const MAX_REGISTER_PARAMS: i32 = MAX_TFS_BUILTIN_REGISTER_PARAMS;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToObjectDescriptor {
    pub base: StaticCallInterfaceDescriptor<ToObjectDescriptor>,
}

rt::derives!(ToObjectDescriptor, base: StaticCallInterfaceDescriptor<ToObjectDescriptor>);

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ToObjectDescriptorParameterIndices {
    __dummy = -1,
    Input,
    ParameterCount,
}

impl ToObjectDescriptorParameterIndices {
    pub const CONTEXT: Self = Self::ParameterCount;
}

impl ToObjectDescriptor {
    pub const MAX_REGISTER_PARAMS: i32 = MAX_TFS_BUILTIN_REGISTER_PARAMS;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncBlockCounterDescriptor {
    pub base: StaticCallInterfaceDescriptor<IncBlockCounterDescriptor>,
}

rt::derives!(IncBlockCounterDescriptor, base: StaticCallInterfaceDescriptor<IncBlockCounterDescriptor>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetTemplateObjectDescriptor {
    pub base: StaticCallInterfaceDescriptor<GetTemplateObjectDescriptor>,
}

rt::derives!(GetTemplateObjectDescriptor, base: StaticCallInterfaceDescriptor<GetTemplateObjectDescriptor>);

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
    pub const CONTEXT: Self = Self::ParameterCount;
}

impl GetTemplateObjectDescriptor {
    pub const MAX_REGISTER_PARAMS: i32 = MAX_TFS_BUILTIN_REGISTER_PARAMS;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForInNextDescriptor {
    pub base: StaticCallInterfaceDescriptor<ForInNextDescriptor>,
}

rt::derives!(ForInNextDescriptor, base: StaticCallInterfaceDescriptor<ForInNextDescriptor>);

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
    pub const CONTEXT: Self = Self::ParameterCount;
}

impl ForInNextDescriptor {
    pub const MAX_REGISTER_PARAMS: i32 = MAX_TFS_BUILTIN_REGISTER_PARAMS;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetImportMetaObjectBaselineDescriptor {
    pub base: StaticCallInterfaceDescriptor<GetImportMetaObjectBaselineDescriptor>,
}

rt::derives!(GetImportMetaObjectBaselineDescriptor, base: StaticCallInterfaceDescriptor<GetImportMetaObjectBaselineDescriptor>);

impl GetImportMetaObjectBaselineDescriptor {
    pub const NO_CONTEXT: bool = true;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetIteratorWithFeedbackDescriptor {
    pub base: StaticCallInterfaceDescriptor<GetIteratorWithFeedbackDescriptor>,
}

rt::derives!(GetIteratorWithFeedbackDescriptor, base: StaticCallInterfaceDescriptor<GetIteratorWithFeedbackDescriptor>);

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
    pub const CONTEXT: Self = Self::ParameterCount;
}

impl GetIteratorWithFeedbackDescriptor {
    pub const MAX_REGISTER_PARAMS: i32 = MAX_TFS_BUILTIN_REGISTER_PARAMS;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetIteratorBaselineDescriptor {
    pub base: StaticCallInterfaceDescriptor<GetIteratorBaselineDescriptor>,
}

rt::derives!(GetIteratorBaselineDescriptor, base: StaticCallInterfaceDescriptor<GetIteratorBaselineDescriptor>);

impl GetIteratorBaselineDescriptor {
    pub const NO_CONTEXT: bool = true;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateAsyncFromSyncIteratorBaselineDescriptor {
    pub base: StaticCallInterfaceDescriptor<CreateAsyncFromSyncIteratorBaselineDescriptor>,
}

rt::derives!(CreateAsyncFromSyncIteratorBaselineDescriptor, base: StaticCallInterfaceDescriptor<CreateAsyncFromSyncIteratorBaselineDescriptor>);

impl CreateAsyncFromSyncIteratorBaselineDescriptor {
    pub const NO_CONTEXT: bool = true;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForOfNextBaselineDescriptor {
    pub base: StaticCallInterfaceDescriptor<ForOfNextBaselineDescriptor>,
}

rt::derives!(ForOfNextBaselineDescriptor, base: StaticCallInterfaceDescriptor<ForOfNextBaselineDescriptor>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayDestructureDescriptor {
    pub base: StaticCallInterfaceDescriptor<ArrayDestructureDescriptor>,
}

rt::derives!(ArrayDestructureDescriptor, base: StaticCallInterfaceDescriptor<ArrayDestructureDescriptor>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FulfillPromiseDescriptor {
    pub base: StaticCallInterfaceDescriptor<FulfillPromiseDescriptor>,
}

rt::derives!(FulfillPromiseDescriptor, base: StaticCallInterfaceDescriptor<FulfillPromiseDescriptor>);

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FulfillPromiseDescriptorParameterIndices {
    __dummy = -1,
    Promise,
    Value,
    ParameterCount,
}

impl FulfillPromiseDescriptorParameterIndices {
    pub const CONTEXT: Self = Self::ParameterCount;
}

#[cfg(not(feature = "libv8.so"))]
impl FulfillPromiseDescriptor {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn new() -> Self { Self { base: StaticCallInterfaceDescriptor::new(Self::key()) } }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RejectPromiseDescriptor {
    pub base: StaticCallInterfaceDescriptor<RejectPromiseDescriptor>,
}

#[cfg(feature = "builtins")]
rt::derives!(RejectPromiseDescriptor, base: StaticCallInterfaceDescriptor<RejectPromiseDescriptor>);

#[cfg(feature = "builtins")]
impl RejectPromiseDescriptor {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: StaticCallInterfaceDescriptor::new(Self::key()) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewSloppyArgumentsElementsDescriptor {
    pub base: StaticCallInterfaceDescriptor<NewSloppyArgumentsElementsDescriptor>,
}

rt::derives!(NewSloppyArgumentsElementsDescriptor, base: StaticCallInterfaceDescriptor<NewSloppyArgumentsElementsDescriptor>);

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
    pub const CONTEXT: Self = Self::ParameterCount;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewStrictArgumentsElementsDescriptor {
    pub base: StaticCallInterfaceDescriptor<NewStrictArgumentsElementsDescriptor>,
}

rt::derives!(NewStrictArgumentsElementsDescriptor, base: StaticCallInterfaceDescriptor<NewStrictArgumentsElementsDescriptor>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewRestArgumentsElementsDescriptor {
    pub base: StaticCallInterfaceDescriptor<NewRestArgumentsElementsDescriptor>,
}

rt::derives!(NewRestArgumentsElementsDescriptor, base: StaticCallInterfaceDescriptor<NewRestArgumentsElementsDescriptor>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastNewSloppyArgumentsDescriptor {
    pub base: StaticCallInterfaceDescriptor<FastNewSloppyArgumentsDescriptor>,
}

rt::derives!(FastNewSloppyArgumentsDescriptor, base: StaticCallInterfaceDescriptor<FastNewSloppyArgumentsDescriptor>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastNewStrictArgumentsDescriptor {
    pub base: StaticCallInterfaceDescriptor<FastNewStrictArgumentsDescriptor>,
}

rt::derives!(FastNewStrictArgumentsDescriptor, base: StaticCallInterfaceDescriptor<FastNewStrictArgumentsDescriptor>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastNewRestArgumentsDescriptor {
    pub base: StaticCallInterfaceDescriptor<FastNewRestArgumentsDescriptor>,
}

rt::derives!(FastNewRestArgumentsDescriptor, base: StaticCallInterfaceDescriptor<FastNewRestArgumentsDescriptor>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadFromContextCellDescriptor {
    pub base: StaticCallInterfaceDescriptor<LoadFromContextCellDescriptor>,
}

rt::derives!(LoadFromContextCellDescriptor, base: StaticCallInterfaceDescriptor<LoadFromContextCellDescriptor>);

impl LoadFromContextCellDescriptor {
    pub const NO_CONTEXT: bool = true;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreCurrentContextElementBaselineDescriptor {
    pub base: StaticCallInterfaceDescriptor<StoreCurrentContextElementBaselineDescriptor>,
}

rt::derives!(StoreCurrentContextElementBaselineDescriptor, base: StaticCallInterfaceDescriptor<StoreCurrentContextElementBaselineDescriptor>);

impl StoreCurrentContextElementBaselineDescriptor {
    pub const NO_CONTEXT: bool = true;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreContextElementBaselineDescriptor {
    pub base: StaticCallInterfaceDescriptor<StoreContextElementBaselineDescriptor>,
}

rt::derives!(StoreContextElementBaselineDescriptor, base: StaticCallInterfaceDescriptor<StoreContextElementBaselineDescriptor>);

impl StoreContextElementBaselineDescriptor {
    pub const NO_CONTEXT: bool = true;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DetachContextCellDescriptor {
    pub base: StaticCallInterfaceDescriptor<DetachContextCellDescriptor>,
}

rt::derives!(DetachContextCellDescriptor, base: StaticCallInterfaceDescriptor<DetachContextCellDescriptor>);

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
    pub const CONTEXT: Self = Self::ParameterCount;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringIndexOfDescriptor {
    pub base: StaticCallInterfaceDescriptor<StringIndexOfDescriptor>,
}

rt::derives!(StringIndexOfDescriptor, base: StaticCallInterfaceDescriptor<StringIndexOfDescriptor>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringFastLocaleCompareDescriptor {
    pub base: StaticCallInterfaceDescriptor<StringFastLocaleCompareDescriptor>,
}

rt::derives!(StringFastLocaleCompareDescriptor, base: StaticCallInterfaceDescriptor<StringFastLocaleCompareDescriptor>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmInt32ToHeapNumberDescriptor {
    pub base: StaticCallInterfaceDescriptor<WasmInt32ToHeapNumberDescriptor>,
}

rt::derives!(WasmInt32ToHeapNumberDescriptor, base: StaticCallInterfaceDescriptor<WasmInt32ToHeapNumberDescriptor>);

impl WasmInt32ToHeapNumberDescriptor {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: StaticCallInterfaceDescriptor::new(Self::key()) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTaggedNonSmiToInt32Descriptor {
    pub base: StaticCallInterfaceDescriptor<WasmTaggedNonSmiToInt32Descriptor>,
}

rt::derives!(WasmTaggedNonSmiToInt32Descriptor, base: StaticCallInterfaceDescriptor<WasmTaggedNonSmiToInt32Descriptor>);

impl WasmTaggedNonSmiToInt32Descriptor {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: StaticCallInterfaceDescriptor::new(Self::key()) } }
}

rt::forward!(WasmTaggedNonSmiToInt32Descriptor as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTaggedToFloat64Descriptor {
    pub base: StaticCallInterfaceDescriptor<WasmTaggedToFloat64Descriptor>,
}

rt::derives!(WasmTaggedToFloat64Descriptor, base: StaticCallInterfaceDescriptor<WasmTaggedToFloat64Descriptor>);

impl WasmTaggedToFloat64Descriptor {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: StaticCallInterfaceDescriptor::new(Self::key()) } }
}

rt::forward!(WasmTaggedToFloat64Descriptor as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMemoryGrowDescriptor {
    pub base: StaticCallInterfaceDescriptor<WasmMemoryGrowDescriptor>,
}

rt::derives!(WasmMemoryGrowDescriptor, base: StaticCallInterfaceDescriptor<WasmMemoryGrowDescriptor>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmInternalFunctionCreateExternalDescriptor {
    pub base: StaticCallInterfaceDescriptor<WasmInternalFunctionCreateExternalDescriptor>,
}

rt::derives!(WasmInternalFunctionCreateExternalDescriptor, base: StaticCallInterfaceDescriptor<WasmInternalFunctionCreateExternalDescriptor>);

impl WasmInternalFunctionCreateExternalDescriptor {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: StaticCallInterfaceDescriptor::new(Self::key()) } }
}

rt::forward!(WasmInternalFunctionCreateExternalDescriptor as New: new() -> Self = Self::new);

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmThrowRefDescriptor {
    pub base: StaticCallInterfaceDescriptor<WasmThrowRefDescriptor>,
}

#[cfg(feature = "builtins")]
rt::derives!(WasmThrowRefDescriptor, base: StaticCallInterfaceDescriptor<WasmThrowRefDescriptor>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRethrowExplicitContextDescriptor {
    pub base: StaticCallInterfaceDescriptor<WasmRethrowExplicitContextDescriptor>,
}

rt::derives!(WasmRethrowExplicitContextDescriptor, base: StaticCallInterfaceDescriptor<WasmRethrowExplicitContextDescriptor>);

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WasmRethrowExplicitContextDescriptorParameterIndices {
    __dummy = -1,
    Exception,
    ExplicitContext,
    ParameterCount,
}

impl WasmRethrowExplicitContextDescriptorParameterIndices {
    pub const CONTEXT: Self = Self::ParameterCount;
}

impl WasmRethrowExplicitContextDescriptor {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: StaticCallInterfaceDescriptor::new(Self::key()) } }

    pub const MAX_REGISTER_PARAMS: i32 = MAX_TFS_BUILTIN_REGISTER_PARAMS;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGrowableStackGuardDescriptor {
    pub base: StaticCallInterfaceDescriptor<WasmGrowableStackGuardDescriptor>,
}

rt::derives!(WasmGrowableStackGuardDescriptor, base: StaticCallInterfaceDescriptor<WasmGrowableStackGuardDescriptor>);

impl WasmGrowableStackGuardDescriptor {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: StaticCallInterfaceDescriptor::new(Self::key()) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStackGuardDescriptor {
    pub base: StaticCallInterfaceDescriptor<WasmStackGuardDescriptor>,
}

rt::derives!(WasmStackGuardDescriptor, base: StaticCallInterfaceDescriptor<WasmStackGuardDescriptor>);

impl WasmStackGuardDescriptor {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: StaticCallInterfaceDescriptor::new(Self::key()) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTraceGlobalDescriptor {
    pub base: StaticCallInterfaceDescriptor<WasmTraceGlobalDescriptor>,
}

rt::derives!(WasmTraceGlobalDescriptor, base: StaticCallInterfaceDescriptor<WasmTraceGlobalDescriptor>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTraceMemoryDescriptor {
    pub base: StaticCallInterfaceDescriptor<WasmTraceMemoryDescriptor>,
}

rt::derives!(WasmTraceMemoryDescriptor, base: StaticCallInterfaceDescriptor<WasmTraceMemoryDescriptor>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTraceExitDescriptor {
    pub base: StaticCallInterfaceDescriptor<WasmTraceExitDescriptor>,
}

rt::derives!(WasmTraceExitDescriptor, base: StaticCallInterfaceDescriptor<WasmTraceExitDescriptor>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmAllocateJSArrayDescriptor {
    pub base: StaticCallInterfaceDescriptor<WasmAllocateJSArrayDescriptor>,
}

rt::derives!(WasmAllocateJSArrayDescriptor, base: StaticCallInterfaceDescriptor<WasmAllocateJSArrayDescriptor>);

impl WasmAllocateJSArrayDescriptor {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: StaticCallInterfaceDescriptor::new(Self::key()) } }
}

rt::forward!(WasmAllocateJSArrayDescriptor as New: new() -> Self = Self::new);
