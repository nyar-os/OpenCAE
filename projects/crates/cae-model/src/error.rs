use std::fmt;

use serde::{Serialize, Serializer, ser::SerializeStruct};

/// A stable, machine-readable error.
///
/// Constructors are generated for each concrete failure template. Callers
/// supply only business values; the stable code and human-readable message
/// are projections of the same private error kind. Exit codes follow the
/// CLI contract: `capability/*` maps to `2`, all other failures to `1`.
///
/// The former free code/message constructor and public fields cannot be used:
///
/// ```compile_fail
/// let _ = cae_model::CaeError::new("model/mechanism", "arbitrary text");
/// ```
///
/// ```compile_fail
/// let session = cae_model::OpenCae::new(Default::default());
/// let error = session.solve(None).unwrap_err();
/// let _ = &error.code;
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaeError {
    kind: ErrorKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum ErrorKind {
    Protocol { code: String, message: String },
    AbaqusLine { line: String, error: Box<CaeError> },
    WithElement { element: String, error: Box<CaeError> },
    AnalysisDegenerateElement { f0: String, f1: String },
    AnalysisInvalidAxisSpectrumResponseAxisAvailable { f0: String, f1: String },
    AnalysisInvalidAxisFrequencyResponseAxisAvailable { f0: String, f1: String },
    AnalysisInvalidDampingModalDampingRatioFinite { f0: String },
    AnalysisInvalidDampingSteadyStateDenominatorVanished { f0: String },
    AnalysisInvalidIncrements {},
    AnalysisInvalidIterations {},
    AnalysisInvalidModesNumberModes {},
    AnalysisInvalidModesBucklingModeCount {},
    AnalysisInvalidOptionsAnalysisIterationTension {},
    AnalysisInvalidOptionsToleranceFiniteNonNegative { f0: String },
    AnalysisInvalidPointsFrequencySweepPoints { f0: String },
    AnalysisInvalidPointsInfluenceLineSamplingRequested { f0: String },
    AnalysisInvalidRangeNonNegativeStartFrequency { f0: String },
    AnalysisInvalidRangeEndGreaterFrequencyFinite { f0: String, f1: String },
    AnalysisInvalidSpectrumResponsePointSpectrum {},
    AnalysisInvalidSpectrumPeriodNonNegativeFinite { f0: String },
    AnalysisInvalidSpectrumAccelerationFiniteSpectrum { f0: String },
    AnalysisInvalidStationsInternalForceSamplingStations { f0: String },
    AnalysisInvalidStationsStressRecoveryStationsRequested { f0: String },
    AnalysisInvalidStationsDeflectionSamplingStationsRequested { f0: String },
    AnalysisInvalidTolerance { f0: String },
    AnalysisNonFiniteDisplacement { f0: String, f1: String },
    AnalysisNonFiniteResponse { f0: String, f1: String },
    AnalysisNotConverged { f0: String, f1: String, f2: String, f3: String, f4: String },
    AnalysisSingularTangent { f0: String, f1: String },
    AnalysisUnsupportedBoundary {},
    BucklingNonFinite { f0: String },
    CapabilityNotImplementedKindFormulationSpatialFrame { f0: String },
    CapabilityNotImplementedBuildModalSelfWeight { f0: String },
    CapabilityNotImplementedFrequencyResponseInclinedSupports {},
    CapabilityNotImplementedBucklingMemberBeam3dImplemented { f0: String },
    CapabilityNotImplementedStressRecoveryMemberBeam3d { f0: String },
    CapabilityNotImplementedDeflectionControlMemberBeam3d { f0: String },
    CapabilityNotImplementedSupportedGeometricNonlinearElements {},
    CapabilityNotImplementedGeometricNonlinearInclinedSupports {},
    CapabilityNotImplementedInsteadFeatureMembersLinear { f0: String },
    CapabilityNotImplementedDElementsDimensionBeam { f0: String },
    CapabilityNotImplementedSupportDirectionNodeAvailable { f0: String },
    CapabilityNotImplementedInfluenceLineModelsTwo {},
    CliInvalidOption { f0: String },
    CliInvalidUnits { f0: String },
    CliUnknownFormat { f0: String },
    CombinationDuplicatePattern { f0: String, f1: String },
    CombinationInvalidFactorNameLoadsGravityFactors { f0: String, f1: String, f2: String, f3: String },
    CombinationInvalidFactorPatternNameFactorLoad { f0: String, f1: String },
    CombinationInvalidFactorFactorsLoadCombinationFinite { f0: String },
    CombinationInvalidFactorLoadsGravityThermalFactors { f0: String },
    CombinationInvalidFactorThermalFactorLoadCombination { f0: String },
    CombinationInvalidFactorPatternFactorLoadCombination { f0: String, f1: String },
    CombinationInvalidNameNonLoadCombinationEmpty {},
    CombinationInvalidNameReferencesPatternLoadCombination { f0: String },
    CombinationNoneBucklingLoadCombinationsDefined {},
    CombinationNoneLoadCombinationsDefinedAdd {},
    CombinationUnknownPattern { f0: String, f1: String },
    DocumentDimension { f0: String },
    DocumentDimensionMismatchAddIdZSet { f0: String, f1: String },
    DocumentDimensionMismatchMoveIdZSet { f0: String, f1: String },
    DocumentDimensionMismatchUsesThereforeBeam3dId { f0: String },
    DocumentDimensionMismatchNonZeroGzSet { f0: String },
    DocumentDimensionMismatchLoadApplyZSet { f0: String },
    DocumentDimensionMismatchTranslationConstrainZSet { f0: String },
    DocumentDimensionMismatchRxRyConstrainRotation { f0: String },
    DocumentDimensionMismatchInclinedSupportDirectionDocuments { f0: String },
    DocumentDimensionMismatchKzSpringApplySet { f0: String },
    DocumentDimensionMismatchKrRotationalSpringsSpring { f0: String },
    DocumentDimensionMismatchDisplacementPrescribeZSet { f0: String },
    DocumentDimensionMismatchRzPrescribedRotationsPrescribe { f0: String },
    DocumentDimensionMismatchMxMyMomentApply { f0: String },
    DocumentDimensionMismatchBeam3dThreeDimensionalDocument { f0: String },
    DocumentInvalidGravity {},
    DocumentParse { f0: String },
    DocumentSerializeLibrarySerializeError { f0: String },
    DocumentSerializeDocumentSerializeError { f0: String },
    DocumentSerializeResultSerializeError { f0: String },
    DocumentSerializeHeatResultSerializeError { f0: String },
    DocumentSerializeModalResultSerializeError { f0: String },
    DocumentSerializeBucklingResultSerializeError { f0: String },
    DocumentSerializeBucklingCombinationResultSerialize { f0: String },
    DocumentSerializeInternalForceResultSerialize { f0: String },
    DocumentSerializeReactionSummarySerializeError { f0: String },
    DocumentSerializeStressResultSerializeError { f0: String },
    DocumentSerializeDeflectionResultSerializeError { f0: String },
    DocumentSerializeInfluenceLineResultSerialize { f0: String },
    DocumentSerializeTrainInfluenceLineResult { f0: String },
    DocumentSerializeNodalStressResultSerialize { f0: String },
    DocumentSerializeLoadCaseSummarySerialize { f0: String },
    DocumentSerializeModelSummarySerializeError { f0: String },
    DocumentSerializeCombinationResultSerializeError { f0: String },
    DocumentSerializeEnvelopeReportSerializeError { f0: String },
    DocumentSerializeSpectrumResponseResultSerialize { f0: String },
    DocumentSerializeFrequencyResponseResultSerialize { f0: String },
    DocumentSerializeConstructionStageResultSerialize { f0: String },
    DocumentSerializeNonlinearResultSerializeError { f0: String },
    DocumentSerializeTensionResultSerializeError { f0: String },
    DocumentSerializeMatrixReportSerializeError { f0: String },
    ElementDegenerateIdIdenticalStartEnd { f0: String },
    ElementDegenerateNeedsReconnectId { f0: String },
    ElementDegenerateMergingWouldCollapseZero { f0: String, f1: String, f2: String },
    ElementDegenerateIdenticalStartEndNodes { f0: String },
    ElementDistributedLoadRequiresBeamInsteadIdCarryW { f0: String },
    ElementDistributedLoadRequiresBeamSpanIdCarryTruss { f0: String },
    ElementDistributedLoadRequiresBeamAppliedElementsWBeam { f0: String },
    ElementDuplicateId { f0: String },
    ElementGradientRequiresBeamIdTrussCarryGradient { f0: String },
    ElementGradientRequiresBeamGradientsImplementedTwoDimensional { f0: String },
    ElementInactiveDof { f0: String },
    ElementInvalidDistributedLoadWIdDistributedLoad { f0: String },
    ElementInvalidDistributedLoadNameIdDistributedLoad { f0: String, f1: String },
    ElementInvalidDistributedLoadWDistributedLoadFinite { f0: String },
    ElementInvalidDistributedLoadNameDistributedLoadFinite { f0: String, f1: String },
    ElementInvalidFractionSplitFractionStrictlyBetween { f0: String, f1: String },
    ElementInvalidFractionSplittingProduceCoordinatesId { f0: String, f1: String },
    ElementInvalidInertiaValueBeamIdInertia { f0: String, f1: String },
    ElementInvalidInertiaExplicitBeamMaterialSection { f0: String },
    ElementInvalidInertiaValueBeam3dIdInertia { f0: String, f1: String },
    ElementInvalidInertiaExplicitMaterialSectionProvides { f0: String },
    ElementInvalidInertiaInertiaweakBeam3dIdFinite { f0: String },
    ElementInvalidInertiaBeamFiniteInertiaPositive { f0: String },
    ElementInvalidInertiaBeamMaterialSectionProvides { f0: String },
    ElementInvalidInertiaMaterialSectionProvidesBeam3d { f0: String },
    ElementInvalidInertiaInertiaweakBeam3dFinitePositive { f0: String },
    ElementInvalidLoadSpanNeedsNeitherIdBoth { f0: String },
    ElementInvalidLoadSpanIdSatisfySpanStart { f0: String, f1: String, f2: String },
    ElementInvalidLoadSpanSatisfySpanStartEnd { f0: String, f1: String, f2: String },
    ElementInvalidLoadSpanDeclareFractionBothDistributed { f0: String },
    ElementInvalidLoadSpanBindingPair,
    SessionArgumentInvalidReason { reason: String },
    DocumentSerializeNapiResponse { error: String },
    CombinationUnknownNameNapi { name: String },
    ElementInvalidOrientationIdFiniteVectorOrientation { f0: String },
    ElementInvalidOrientationZeroIdVectorOrientation { f0: String },
    ElementInvalidOrientationParallelMemberAxisId { f0: String },
    ElementInvalidOrientationAngleIdFiniteOrientation { f0: String },
    ElementInvalidOrientationFiniteVectorOrientation {},
    ElementInvalidOrientationZeroVectorOrientation {},
    ElementInvalidOrientationParallelMemberAxisVector {},
    ElementInvalidOrientationAngleFiniteOrientation {},
    ElementInvalidRelease { f0: String },
    ElementInvalidTemperature { f0: String },
    ElementInvalidTemperatureGradientIdTemperatureGradientFinite { f0: String },
    ElementInvalidTemperatureGradientTemperatureGradientFinite { f0: String },
    ElementInvalidTorsionValueIdFiniteBeam3d { f0: String, f1: String },
    ElementInvalidTorsionExplicitIdMaterialSection { f0: String },
    ElementInvalidTorsionFiniteMaterialSectionProvides { f0: String },
    ElementMissingDistributedLoad { f0: String },
    ElementReleaseRequiresBeam { f0: String },
    ElementSplitUnsupportedLoadPartialSpanDistributedLoad { f0: String },
    ElementSplitUnsupportedLoadLinearlyVaryingDistributedLoad { f0: String },
    ElementSplitUnsupportedLoadThroughDepthTemperatureGradient { f0: String },
    ElementTensionOnlyRequiresTruss { f0: String },
    ElementUnknownIdId { f0: String },
    ElementUnknownIdTrack { f0: String },
    ElementUnknownIdReason3 { f0: String },
    ElementUnknownIdEvaluated { f0: String },
    ElementUnknownNodeIdReferencesNode { f0: String, f1: String },
    ElementUnknownNodeReason2 { f0: String, f1: String },
    ElementUnknownNodeReason3 { f0: String, f1: String },
    ElementUnknownNodeReferencesNode { f0: String, f1: String },
    ElementUnknownNodeReason5 { f0: String },
    ElementZeroLengthMovingNodeWouldCollapse { f0: String, f1: String },
    ElementZeroLengthIdZeroLength { f0: String },
    ElementZeroLengthSplittingSegmentWouldCollapse { f0: String, f1: String },
    ElementZeroLengthZeroLength { f0: String },
    ExportInvalidContourUnsupportedQuantityOtherValid { f0: String },
    ExportInvalidContourOptionAppliesSvgPdf { f0: String },
    ExportInvalidDrawingUnsupportedKindOtherValid { f0: String },
    ExportInvalidDrawingOptionAppliesPdfSvg { f0: String },
    ExportInvalidDrawingContourOptionsCombinedSvg {},
    ExportInvalidModelCoordinatesFiniteDrawnSvg {},
    ExportInvalidModelModeShapesCarryEntry {},
    ExportInvalidModelExportFindSvgNode { f0: String, f1: String },
    ExportInvalidModelVtkExportFindNode { f0: String, f1: String },
    ExportInvalidScale { f0: String },
    ExportMismatchNodesSolutionMatchModel {},
    ExportMismatchCountSolutionMatchModel {},
    ExportNoBeamDiagramForceModelMembersDiagram {},
    ExportNoBeamDiagramModelMembersDiagramDraw {},
    ExportNoEnvelope {},
    ExportNoModes {},
    ExportNoReactions {},
    ExportNoSolutionDisplacementDrawModelNodes {},
    ExportNoSolutionReactionDrawModelNodes {},
    ExportNoSolutionOverlayShapeModelNodes {},
    ExportNoSolutionModeShapeDrawModel {},
    ExportNoSolutionSummaryDrawModelNodes {},
    ExportNoSolutionShapeDrawModelNodes {},
    FileExists { f0: String },
    HeatInvalidAmbientAmbientTemperatureFinite { f0: String },
    HeatInvalidAmbientReason2 { f0: String },
    HeatInvalidConvectionIdConvectionCoefficientPositive { f0: String, f1: String },
    HeatInvalidConvectionReason2 { f0: String, f1: String },
    HeatInvalidConvectionConvectionCoefficientPositiveFinite { f0: String, f1: String },
    HeatInvalidPerimeterIdPerimeterPositiveFinite { f0: String, f1: String },
    HeatInvalidPerimeterReason2 { f0: String, f1: String },
    HeatInvalidPerimeterPerimeterPositiveFinite { f0: String, f1: String },
    HeatMissingAmbient {},
    HeatMissingPerimeter { f0: String },
    HeatNoFixedTemperatureSteadyStateNodeHeat {},
    HeatNoFixedTemperatureMatrixSingularEveryConnected {},
    HeatNoFixedTemperatureSolutionFiniteCheckTemperatures {},
    ImportAbaqusDuplicateElement { f0: String, f1: String },
    ImportAbaqusDuplicateNode { f0: String, f1: String },
    ImportAbaqusElementWithoutSection { f0: String, f1: String, f2: String },
    ImportAbaqusMalformedLine { f0: String, f1: String },
    ImportAbaqusNoNodes {},
    ImportAbaqusUnknownElement { f0: String, f1: String },
    ImportAbaqusUnknownMaterial { f0: String, f1: String, f2: String },
    ImportAbaqusUnknownNodeIdReferencesLineNode { f0: String, f1: String, f2: String },
    ImportAbaqusUnknownNodeKeywordReferencesSetTarget { f0: String, f1: String, f2: String },
    ImportAbaqusUnknownNodeContainsSetTargetId { f0: String, f1: String, f2: String },
    ImportAbaqusUnsupportedBeamBeamRepresentedThreeDimensional { f0: String, f1: String },
    ImportAbaqusUnsupportedBeamBeam3dMembersProducedAbaqus { f0: String },
    ImportAbaqusUnsupportedBeamSection { f0: String, f1: String },
    ImportAbaqusUnsupportedElementType { f0: String, f1: String },
    ImportAbaqusUnsupportedInclude { f0: String, f1: String },
    InfluenceEmptyTrain {},
    InfluenceInvalidAxleLoad {},
    InfluenceInvalidComponent { f0: String, f1: String },
    InfluenceInvalidPosition { f0: String },
    InfluenceInvalidStep { f0: String },
    InfluenceLoadsPresent {},
    InfluenceNegativeSpacing {},
    InfluenceSpacingMismatch { f0: String, f1: String, f2: String },
    InfluenceTrackNotBeam { f0: String, f1: String },
    IoRead { f0: String, f1: String },
    IoWriteCreateDirectoryError { f0: String, f1: String },
    IoWriteWriteError { f0: String, f1: String },
    IoWriteExportCreateDirectoryError { f0: String, f1: String },
    LoadInvalidHeatIdHeatFlowNode { f0: String, f1: String },
    LoadInvalidHeatHeatFlowNodeFinite { f0: String, f1: String },
    LoadUnknownLoadPatternLoadEntryNode { f0: String, f1: String },
    LoadUnknownLoadRemoveNodeLoadEntry { f0: String },
    LoadUnknownNode { f0: String },
    MaterialInvalidMaterialEPositive { f0: String, f1: String, f2: String },
    MaterialInvalidCrossSectionalAreaFinite { f0: String, f1: String },
    MaterialInvalidEffectiveAreaFinitePositive { f0: String, f1: String },
    MaterialInvalidEValueFinitePositive { f0: String },
    MaterialInvalidValueFinitePositive { f0: String },
    MaterialInvalidAllowableStress { f0: String },
    MaterialInvalidAlpha { f0: String },
    MaterialInvalidConductivityThermalConductivityPositiveFinite { f0: String },
    MaterialInvalidConductivityHeatConductionAnalysisOther { f0: String },
    MaterialInvalidDensityMaterialFiniteNonNegative { f0: String },
    MaterialInvalidDensityModalAnalysisNodalPositive { f0: String },
    MaterialInvalidDensityModelSummaryFiniteNon { f0: String },
    MaterialInvalidDensityGravityPositiveMassDensity { f0: String },
    MaterialInvalidPoisson { f0: String },
    MaterialInvalidSectionIDepthHalfFlange {},
    MaterialInvalidSectionIWebWidthFlange {},
    MaterialInvalidSectionBoxWallHeightHalf {},
    MaterialInvalidSectionTubeOuterDiameterGreater {},
    MaterialInvalidSectionChannelDepthHalfFlange {},
    MaterialInvalidSectionChannelWebWidthFlange {},
    MaterialInvalidSectionShapeNamePositiveFinite { f0: String, f1: String, f2: String },
    MaterialInvalidShearMaterialValueShearModulus { f0: String },
    MaterialInvalidShearDerivedSupplyExplicitShear {},
    MaterialMissingAlphaChangeDeclaresTemperatureMaterial { f0: String },
    MaterialMissingAlphaGradientDeclaresTemperatureMaterial { f0: String },
    MaterialMissingSectionElementsProvideExtremeFibre {},
    MaterialMissingSectionNeedsBeamParametricStress { f0: String },
    MaterialMissingSectionDeclaresTemperatureGradientDefine { f0: String },
    MaterialUnknownPreset { f0: String, f1: String },
    ModalNoModes {},
    ModalZeroMassRowDegreeFreedomDof { f0: String },
    ModalZeroMassColumnDegreeFreedomDof { f0: String },
    ModelMechanismPivotNearZeroStiffness {},
    ModelMechanismSolutionNonFiniteValues {},
    ModelMechanismModalDegreesFreedomAvailable {},
    ModelMechanismUnconstrainedBucklingDegreesFreedom {},
    ModelMechanismPositiveDefiniteProceedStiffness {},
    ModelMechanismNonlinearDegreesFreedomAvailable {},
    ModelNoElements {},
    ModelNoNodes {},
    NodeDuplicateId { f0: String },
    NodeInvalidCoordinateNeedsMoveIdX { f0: String },
    NodeInvalidCoordinateCoordinatesIdFiniteX { f0: String, f1: String, f2: String, f3: String },
    NodeInvalidCoordinateSummaryProducedFiniteCoordinates { f0: String },
    NodeInvalidMassIdMassNodeFinite { f0: String, f1: String },
    NodeInvalidMassMassNodeFiniteNon { f0: String, f1: String },
    NodeInvalidTemperatureIdFixedTemperatureNode { f0: String },
    NodeInvalidTemperatureFixedTemperatureNodeFinite { f0: String },
    NodeMergeInvalid { f0: String },
    NodeReferencedByElement { f0: String, f1: String },
    NodeReferencedByLoad { f0: String },
    NodeReferencedBySupport { f0: String },
    NodeUnknownIdIdNode { f0: String },
    NodeUnknownIdNode { f0: String },
    NodeUnknownIdReason3 { f0: String },
    NodeUnknownIdReason4 { f0: String },
    PatternInvalidName {},
    PatternUnknownPattern { f0: String },
    ResultNoReaction { f0: String },
    ResultUnknownElement { f0: String },
    ResultUnknownNode { f0: String },
    SectionInvalidDimensionsITfHalfFlange { f0: String, f1: String },
    SectionInvalidDimensionsIWebTwB { f0: String, f1: String },
    SectionInvalidDimensionsRectangularTubeWallHalf { f0: String, f1: String, f2: String },
    SectionInvalidDimensionsChannelTfHalfFlange { f0: String, f1: String },
    SectionInvalidDimensionsChannelWebTwB { f0: String, f1: String },
    SectionInvalidDimensionsAngleWHeightWidth { f0: String, f1: String, f2: String },
    SectionInvalidDimensionsTfTFlangeHeight { f0: String, f1: String },
    SectionInvalidDimensionsWebTwBT { f0: String, f1: String },
    SectionInvalidDimensionsZWWidthT { f0: String, f1: String },
    SectionInvalidDimensionsZHalfHeightT { f0: String, f1: String },
    SectionInvalidDimensionsShapeNamePositiveFinite { f0: String, f1: String, f2: String },
    SectionInvalidPolygon { f0: String, f1: String },
    SectionInvalidSecondMomentsFiniteIxySectionSecond { f0: String, f1: String, f2: String },
    SectionInvalidSecondMomentsPositiveSectionSecondMoments { f0: String, f1: String },
    SectionInvalidSecondMomentsSemidefiniteNonNegativePositive { f0: String, f1: String, f2: String, f3: String },
    SectionPolygonDegenerateNeedsDistinctVerticesGot { f0: String },
    SectionPolygonDegenerateAreaTooSmallCompute { f0: String },
    SectionPolygonSelfIntersecting {},
    SectionPolygonTooFewVertices { f0: String },
    SessionArgumentInvalidUpdateNeedsEndpointConvection { f0: String },
    SessionArgumentInvalidDistributedCombineClearLoad { f0: String },
    SessionArgumentInvalidCombineClearTemperatureValue { f0: String },
    SessionNoDocument {},
    SpectrumInvalidCombination { f0: String },
    SpectrumInvalidDampingCombinationCqcModalDamping {},
    SpectrumInvalidDampingFiniteValueCqcModal { f0: String },
    StageDuplicateName { f0: String },
    StageInvalidFactor { f0: String },
    StageInvalidName {},
    StageNoElements { f0: String },
    StageNone {},
    StageUnknownElement { f0: String, f1: String },
    SupportInvalidDirectionNxNySupportFinite { f0: String, f1: String, f2: String },
    SupportInvalidDirectionAlreadyGlobalConstraintPrescribed { f0: String },
    SupportInvalidDirectionSupportFiniteNonZero { f0: String },
    SupportInvalidPrescribed {},
    SupportInvalidSpringFiniteNonNegativeSpring { f0: String },
    SupportInvalidSpringStrictlyPositiveSpringStiffness { f0: String },
    SupportMergeConflict { f0: String, f1: String, f2: String },
    SupportNoFreedomKxKyKzKr {},
    SupportNoFreedomUxUyUzDisplacement {},
    SupportNoFreedomDxDyDzSupport {},
    SupportNoFreedomDxDyDzRz {},
    SupportNoFreedomRxRyDxDy {},
    SupportUnknownNodeSupportReferencesNode { f0: String },
    SupportUnknownNodeReason2 { f0: String },
    SupportUnknownSupport { f0: String },
}

#[allow(clippy::too_many_arguments)]
impl CaeError {
    /// Explicit protocol boundary for validation issues and upstream mesh
    /// failures whose code/message already form one external protocol value.
    fn protocol(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self { kind: ErrorKind::Protocol { code: code.into(), message: message.into() } }
    }

    /// Reconstructs the first blocking validation issue at its protocol boundary.
    pub(crate) fn from_issue(issue: crate::validate::Issue) -> Self {
        Self::protocol(issue.code, issue.message)
    }

    /// Reconstructs an upstream mesh failure at its protocol boundary.
    pub(crate) fn from_mesh(error: science_mesh::MeshError) -> Self {
        Self::protocol(error.code(), error.message())
    }

    /// Adds the Abaqus source line while preserving the wrapped failure code.
    pub(crate) fn abaqus_line(line: impl fmt::Display, error: Self) -> Self {
        Self { kind: ErrorKind::AbaqusLine { line: line.to_string(), error: Box::new(error) } }
    }

    /// Adds the failing element while preserving the wrapped failure code.
    pub(crate) fn with_element(element: impl Into<String>, error: Self) -> Self {
        Self { kind: ErrorKind::WithElement { element: element.into(), error: Box::new(error) } }
    }

    /// `analysis/degenerate-element`: the bar between nodes `{}` and `{}` collapses to zero length during the nonlinear iteration
    pub(crate) fn analysis_degenerate_element(f0: impl Into<String>, f1: impl Into<String>) -> Self {
        Self { kind: ErrorKind::AnalysisDegenerateElement { f0: f0.into(), f1: f1.into() } }
    }

    /// `analysis/invalid-axis`: response-spectrum axis {axis} is not available in a {}-dimensional model; use axis 0 or 1
    pub(crate) fn analysis_invalid_axis_spectrum_response_axis_available(f0: impl Into<String>, f1: impl Into<String>) -> Self {
        Self { kind: ErrorKind::AnalysisInvalidAxisSpectrumResponseAxisAvailable { f0: f0.into(), f1: f1.into() } }
    }

    /// `analysis/invalid-axis`: frequency-response axis {axis} is not available in a {}-dimensional model; use axis 0 or 1
    pub(crate) fn analysis_invalid_axis_frequency_response_axis_available(
        f0: impl Into<String>,
        f1: impl Into<String>,
    ) -> Self {
        Self { kind: ErrorKind::AnalysisInvalidAxisFrequencyResponseAxisAvailable { f0: f0.into(), f1: f1.into() } }
    }

    /// `analysis/invalid-damping`: the modal damping ratio must be finite and positive (currently {damping_ratio})
    pub(crate) fn analysis_invalid_damping_modal_damping_ratio_finite(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::AnalysisInvalidDampingModalDampingRatioFinite { f0: f0.into() } }
    }

    /// `analysis/invalid-damping`: the steady-state denominator vanished at {frequency_hz} Hz
    pub(crate) fn analysis_invalid_damping_steady_state_denominator_vanished(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::AnalysisInvalidDampingSteadyStateDenominatorVanished { f0: f0.into() } }
    }

    /// `analysis/invalid-increments`: the nonlinear load increments must be at least 1
    pub(crate) fn analysis_invalid_increments() -> Self {
        Self { kind: ErrorKind::AnalysisInvalidIncrements {} }
    }

    /// `analysis/invalid-iterations`: the nonlinear iteration limit must be at least 1
    pub(crate) fn analysis_invalid_iterations() -> Self {
        Self { kind: ErrorKind::AnalysisInvalidIterations {} }
    }

    /// `analysis/invalid-modes`: the number of modes must be at least 1
    pub(crate) fn analysis_invalid_modes_number_modes() -> Self {
        Self { kind: ErrorKind::AnalysisInvalidModesNumberModes {} }
    }

    /// `analysis/invalid-modes`: buckling mode count must be at least 1
    pub(crate) fn analysis_invalid_modes_buckling_mode_count() -> Self {
        Self { kind: ErrorKind::AnalysisInvalidModesBucklingModeCount {} }
    }

    /// `analysis/invalid-options`: tension-only analysis requires at least one iteration
    pub(crate) fn analysis_invalid_options_analysis_iteration_tension() -> Self {
        Self { kind: ErrorKind::AnalysisInvalidOptionsAnalysisIterationTension {} }
    }

    /// `analysis/invalid-options`: tension-only tolerance must be finite and non-negative (currently {tolerance})
    pub(crate) fn analysis_invalid_options_tolerance_finite_non_negative(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::AnalysisInvalidOptionsToleranceFiniteNonNegative { f0: f0.into() } }
    }

    /// `analysis/invalid-points`: the frequency sweep requires at least 2 points (currently {points})
    pub(crate) fn analysis_invalid_points_frequency_sweep_points(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::AnalysisInvalidPointsFrequencySweepPoints { f0: f0.into() } }
    }

    /// `analysis/invalid-points`: influence line sampling requires at least 2 points, but {points} were requested
    pub(crate) fn analysis_invalid_points_influence_line_sampling_requested(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::AnalysisInvalidPointsInfluenceLineSamplingRequested { f0: f0.into() } }
    }

    /// `analysis/invalid-range`: the start frequency must be finite and non-negative (currently {start_hz})
    pub(crate) fn analysis_invalid_range_non_negative_start_frequency(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::AnalysisInvalidRangeNonNegativeStartFrequency { f0: f0.into() } }
    }

    /// `analysis/invalid-range`: the end frequency must be finite and greater than the start frequency (currently {start_hz}..{end_hz})
    pub(crate) fn analysis_invalid_range_end_greater_frequency_finite(f0: impl Into<String>, f1: impl Into<String>) -> Self {
        Self { kind: ErrorKind::AnalysisInvalidRangeEndGreaterFrequencyFinite { f0: f0.into(), f1: f1.into() } }
    }

    /// `analysis/invalid-spectrum`: the response spectrum requires at least one point
    pub(crate) fn analysis_invalid_spectrum_response_point_spectrum() -> Self {
        Self { kind: ErrorKind::AnalysisInvalidSpectrumResponsePointSpectrum {} }
    }

    /// `analysis/invalid-spectrum`: spectrum period must be finite and non-negative (currently {})
    pub(crate) fn analysis_invalid_spectrum_period_non_negative_finite(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::AnalysisInvalidSpectrumPeriodNonNegativeFinite { f0: f0.into() } }
    }

    /// `analysis/invalid-spectrum`: spectrum acceleration must be finite (currently {})
    pub(crate) fn analysis_invalid_spectrum_acceleration_finite_spectrum(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::AnalysisInvalidSpectrumAccelerationFiniteSpectrum { f0: f0.into() } }
    }

    /// `analysis/invalid-stations`: internal force sampling requires at least 2 stations, but {stations} were requested
    pub(crate) fn analysis_invalid_stations_internal_force_sampling_stations(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::AnalysisInvalidStationsInternalForceSamplingStations { f0: f0.into() } }
    }

    /// `analysis/invalid-stations`: stress recovery requires at least 2 stations, but {stations} were requested
    pub(crate) fn analysis_invalid_stations_stress_recovery_stations_requested(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::AnalysisInvalidStationsStressRecoveryStationsRequested { f0: f0.into() } }
    }

    /// `analysis/invalid-stations`: deflection sampling requires at least 2 stations, but {stations} were requested
    pub(crate) fn analysis_invalid_stations_deflection_sampling_stations_requested(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::AnalysisInvalidStationsDeflectionSamplingStationsRequested { f0: f0.into() } }
    }

    /// `analysis/invalid-tolerance`: the nonlinear convergence tolerance must be finite and positive (currently {tolerance})
    pub(crate) fn analysis_invalid_tolerance(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::AnalysisInvalidTolerance { f0: f0.into() } }
    }

    /// `analysis/non-finite-displacement`: the nonlinear iteration produced non-finite displacements at load step {step}/{increments}
    pub(crate) fn analysis_non_finite_displacement(f0: impl Into<String>, f1: impl Into<String>) -> Self {
        Self { kind: ErrorKind::AnalysisNonFiniteDisplacement { f0: f0.into(), f1: f1.into() } }
    }

    /// `analysis/non-finite-response`: the steady-state amplitude of node `{}` is not finite at {frequency_hz} Hz
    pub(crate) fn analysis_non_finite_response(f0: impl Into<String>, f1: impl Into<String>) -> Self {
        Self { kind: ErrorKind::AnalysisNonFiniteResponse { f0: f0.into(), f1: f1.into() } }
    }

    /// `analysis/not-converged`: geometric nonlinear analysis did not converge after {max_iterations} iterations at load step {step}/{increments} (residual {residual_norm:.6e}, tolerance {tolerance:.6e})
    pub(crate) fn analysis_not_converged(
        f0: impl Into<String>,
        f1: impl Into<String>,
        f2: impl Into<String>,
        f3: impl Into<String>,
        f4: impl Into<String>,
    ) -> Self {
        Self {
            kind: ErrorKind::AnalysisNotConverged { f0: f0.into(), f1: f1.into(), f2: f2.into(), f3: f3.into(), f4: f4.into() },
        }
    }

    /// `analysis/singular-tangent`: the nonlinear tangent is singular at load step {step}/{increments}; the configuration is unstable
    pub(crate) fn analysis_singular_tangent(f0: impl Into<String>, f1: impl Into<String>) -> Self {
        Self { kind: ErrorKind::AnalysisSingularTangent { f0: f0.into(), f1: f1.into() } }
    }

    /// `analysis/unsupported-boundary`: frequency-response analysis requires homogeneous supports; non-zero prescribed displacements are not supported
    pub(crate) fn analysis_unsupported_boundary() -> Self {
        Self { kind: ErrorKind::AnalysisUnsupportedBoundary {} }
    }

    /// `buckling/non-finite`: the axial force of element `{}` is not finite
    pub(crate) fn buckling_non_finite(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::BucklingNonFinite { f0: f0.into() } }
    }

    /// `capability/not-implemented`: kind `beam` is the two-dimensional beam formulation; use `beam3d` for spatial frame members in a dimension=3 document (element `{id}`)
    pub(crate) fn capability_not_implemented_kind_formulation_spatial_frame(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::CapabilityNotImplementedKindFormulationSpatialFrame { f0: f0.into() } }
    }

    /// `capability/not-implemented`: {feature} is not implemented; this build supports 2D truss/beam, 3D truss, linear static, modal, self-weight and linear buckling analysis (truss2d/beam2d/truss3d/modal/buckling)
    pub(crate) fn capability_not_implemented_build_modal_self_weight(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::CapabilityNotImplementedBuildModalSelfWeight { f0: f0.into() } }
    }

    /// `capability/not-implemented`: frequency-response analysis with inclined supports is not implemented
    pub(crate) fn capability_not_implemented_frequency_response_inclined_supports() -> Self {
        Self { kind: ErrorKind::CapabilityNotImplementedFrequencyResponseInclinedSupports {} }
    }

    /// `capability/not-implemented`: buckling is not implemented for beam3d member `{}`
    pub(crate) fn capability_not_implemented_buckling_member_beam3d_implemented(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::CapabilityNotImplementedBucklingMemberBeam3dImplemented { f0: f0.into() } }
    }

    /// `capability/not-implemented`: stress recovery is not implemented for beam3d member `{}`
    pub(crate) fn capability_not_implemented_stress_recovery_member_beam3d(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::CapabilityNotImplementedStressRecoveryMemberBeam3d { f0: f0.into() } }
    }

    /// `capability/not-implemented`: deflection control is not implemented for beam3d member `{}`
    pub(crate) fn capability_not_implemented_deflection_control_member_beam3d(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::CapabilityNotImplementedDeflectionControlMemberBeam3d { f0: f0.into() } }
    }

    /// `capability/not-implemented`: geometric nonlinear analysis of beam elements is not implemented; only truss models are supported
    pub(crate) fn capability_not_implemented_supported_geometric_nonlinear_elements() -> Self {
        Self { kind: ErrorKind::CapabilityNotImplementedSupportedGeometricNonlinearElements {} }
    }

    /// `capability/not-implemented`: geometric nonlinear analysis with inclined supports is not implemented
    pub(crate) fn capability_not_implemented_geometric_nonlinear_inclined_supports() -> Self {
        Self { kind: ErrorKind::CapabilityNotImplementedGeometricNonlinearInclinedSupports {} }
    }

    /// `capability/not-implemented`: {feature} is not implemented for beam3d members; use linear static analysis instead
    pub(crate) fn capability_not_implemented_instead_feature_members_linear(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::CapabilityNotImplementedInsteadFeatureMembersLinear { f0: f0.into() } }
    }

    /// `capability/not-implemented`: 3D beam elements (element `{}`) are not implemented; beam supports dimension=2 only
    pub(crate) fn capability_not_implemented_d_elements_dimension_beam(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::CapabilityNotImplementedDElementsDimensionBeam { f0: f0.into() } }
    }

    /// `capability/not-implemented`: an inclined support direction on node `{}` is only available in two-dimensional documents
    pub(crate) fn capability_not_implemented_support_direction_node_available(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::CapabilityNotImplementedSupportDirectionNodeAvailable { f0: f0.into() } }
    }

    /// `capability/not-implemented`: influence line analysis is only implemented for two-dimensional models
    pub(crate) fn capability_not_implemented_influence_line_models_two() -> Self {
        Self { kind: ErrorKind::CapabilityNotImplementedInfluenceLineModelsTwo {} }
    }

    /// `cli/invalid-option`: unknown element type `{other}`; valid values are `truss`, `beam` or `beam3d`
    pub(crate) fn cli_invalid_option(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::CliInvalidOption { f0: f0.into() } }
    }

    /// `cli/invalid-units`: unsupported units `{other}`; valid values are `mm` or `m`
    pub(crate) fn cli_invalid_units(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::CliInvalidUnits { f0: f0.into() } }
    }

    /// `cli/unknown-format`: unknown export format `{other}`; only csv, vtk, md, html, svg or pdf is supported
    pub(crate) fn cli_unknown_format(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::CliUnknownFormat { f0: f0.into() } }
    }

    /// `combination/duplicate-pattern`: load combination `{name}` references pattern `{}` more than once
    pub(crate) fn combination_duplicate_pattern(f0: impl Into<String>, f1: impl Into<String>) -> Self {
        Self { kind: ErrorKind::CombinationDuplicatePattern { f0: f0.into(), f1: f1.into() } }
    }

    /// `combination/invalid-factor`: load combination `{name}` factors must be finite (loads={loads}, gravity={gravity}, thermal={thermal})
    pub(crate) fn combination_invalid_factor_name_loads_gravity_factors(
        f0: impl Into<String>,
        f1: impl Into<String>,
        f2: impl Into<String>,
        f3: impl Into<String>,
    ) -> Self {
        Self {
            kind: ErrorKind::CombinationInvalidFactorNameLoadsGravityFactors {
                f0: f0.into(),
                f1: f1.into(),
                f2: f2.into(),
                f3: f3.into(),
            },
        }
    }

    /// `combination/invalid-factor`: pattern `{}` of load combination `{name}` requires a finite factor
    pub(crate) fn combination_invalid_factor_pattern_name_factor_load(f0: impl Into<String>, f1: impl Into<String>) -> Self {
        Self { kind: ErrorKind::CombinationInvalidFactorPatternNameFactorLoad { f0: f0.into(), f1: f1.into() } }
    }

    /// `combination/invalid-factor`: load combination `{}` factors must be finite
    pub(crate) fn combination_invalid_factor_factors_load_combination_finite(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::CombinationInvalidFactorFactorsLoadCombinationFinite { f0: f0.into() } }
    }

    /// `combination/invalid-factor`: load combination `{}` requires finite loads, gravity and thermal factors
    pub(crate) fn combination_invalid_factor_loads_gravity_thermal_factors(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::CombinationInvalidFactorLoadsGravityThermalFactors { f0: f0.into() } }
    }

    /// `combination/invalid-factor`: load combination `{}` requires a finite thermal factor
    pub(crate) fn combination_invalid_factor_thermal_factor_load_combination(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::CombinationInvalidFactorThermalFactorLoadCombination { f0: f0.into() } }
    }

    /// `combination/invalid-factor`: pattern `{}` of load combination `{}` requires a finite factor
    pub(crate) fn combination_invalid_factor_pattern_factor_load_combination(
        f0: impl Into<String>,
        f1: impl Into<String>,
    ) -> Self {
        Self { kind: ErrorKind::CombinationInvalidFactorPatternFactorLoadCombination { f0: f0.into(), f1: f1.into() } }
    }

    /// `combination/invalid-name`: a load combination requires a non-empty name
    pub(crate) fn combination_invalid_name_non_load_combination_empty() -> Self {
        Self { kind: ErrorKind::CombinationInvalidNameNonLoadCombinationEmpty {} }
    }

    /// `combination/invalid-name`: load combination `{name}` references a pattern with an empty name
    pub(crate) fn combination_invalid_name_references_pattern_load_combination(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::CombinationInvalidNameReferencesPatternLoadCombination { f0: f0.into() } }
    }

    /// `combination/none`: no load combinations are defined; add at least one combination before solving buckling
    pub(crate) fn combination_none_buckling_load_combinations_defined() -> Self {
        Self { kind: ErrorKind::CombinationNoneBucklingLoadCombinationsDefined {} }
    }

    /// `combination/none`: no load combinations are defined; add at least one combination before solving
    pub(crate) fn combination_none_load_combinations_defined_add() -> Self {
        Self { kind: ErrorKind::CombinationNoneLoadCombinationsDefinedAdd {} }
    }

    /// `combination/unknown-pattern`: load combination `{}` references unknown load pattern `{}`
    pub(crate) fn combination_unknown_pattern(f0: impl Into<String>, f1: impl Into<String>) -> Self {
        Self { kind: ErrorKind::CombinationUnknownPattern { f0: f0.into(), f1: f1.into() } }
    }

    /// `document/dimension`: document dimension must be 2 or 3, but is {dimension}
    pub(crate) fn document_dimension(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::DocumentDimension { f0: f0.into() } }
    }

    /// `document/dimension-mismatch`: a two-dimensional document cannot add node `{id}` with z={z}; set dimension to 3 first
    pub(crate) fn document_dimension_mismatch_add_id_z_set(f0: impl Into<String>, f1: impl Into<String>) -> Self {
        Self { kind: ErrorKind::DocumentDimensionMismatchAddIdZSet { f0: f0.into(), f1: f1.into() } }
    }

    /// `document/dimension-mismatch`: a two-dimensional document cannot move node `{id}` to z={z}; set dimension to 3 first
    pub(crate) fn document_dimension_mismatch_move_id_z_set(f0: impl Into<String>, f1: impl Into<String>) -> Self {
        Self { kind: ErrorKind::DocumentDimensionMismatchMoveIdZSet { f0: f0.into(), f1: f1.into() } }
    }

    /// `document/dimension-mismatch`: element `{id}` uses beam3d and therefore requires a dimension=3 document
    pub(crate) fn document_dimension_mismatch_uses_therefore_beam3d_id(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::DocumentDimensionMismatchUsesThereforeBeam3dId { f0: f0.into() } }
    }

    /// `document/dimension-mismatch`: a two-dimensional document cannot set a non-zero gz (currently gz={gz}); set dimension to 3 first
    pub(crate) fn document_dimension_mismatch_non_zero_gz_set(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::DocumentDimensionMismatchNonZeroGzSet { f0: f0.into() } }
    }

    /// `document/dimension-mismatch`: a two-dimensional document cannot apply a Z load (node `{node}`); set dimension to 3 first
    pub(crate) fn document_dimension_mismatch_load_apply_z_set(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::DocumentDimensionMismatchLoadApplyZSet { f0: f0.into() } }
    }

    /// `document/dimension-mismatch`: a two-dimensional document cannot constrain Z translation of node `{node}`; set dimension to 3 first
    pub(crate) fn document_dimension_mismatch_translation_constrain_z_set(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::DocumentDimensionMismatchTranslationConstrainZSet { f0: f0.into() } }
    }

    /// `document/dimension-mismatch`: a two-dimensional document cannot constrain the rx or ry rotation of node `{node}`; set dimension to 3 first
    pub(crate) fn document_dimension_mismatch_rx_ry_constrain_rotation(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::DocumentDimensionMismatchRxRyConstrainRotation { f0: f0.into() } }
    }

    /// `document/dimension-mismatch`: an inclined support direction is only available in two-dimensional documents; node `{node}` cannot use it in this document
    pub(crate) fn document_dimension_mismatch_inclined_support_direction_documents(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::DocumentDimensionMismatchInclinedSupportDirectionDocuments { f0: f0.into() } }
    }

    /// `document/dimension-mismatch`: a two-dimensional document cannot apply a kz spring to node `{node}`; set dimension to 3 first
    pub(crate) fn document_dimension_mismatch_kz_spring_apply_set(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::DocumentDimensionMismatchKzSpringApplySet { f0: f0.into() } }
    }

    /// `document/dimension-mismatch`: a three-dimensional document cannot apply a kr spring to node `{node}`; rotational springs are only available at two-dimensional beam nodes
    pub(crate) fn document_dimension_mismatch_kr_rotational_springs_spring(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::DocumentDimensionMismatchKrRotationalSpringsSpring { f0: f0.into() } }
    }

    /// `document/dimension-mismatch`: a two-dimensional document cannot prescribe a Z displacement for node `{node}`; set dimension to 3 first
    pub(crate) fn document_dimension_mismatch_displacement_prescribe_z_set(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::DocumentDimensionMismatchDisplacementPrescribeZSet { f0: f0.into() } }
    }

    /// `document/dimension-mismatch`: a three-dimensional document cannot prescribe an rz rotation for node `{node}`; prescribed rotations are only available at two-dimensional beam nodes
    pub(crate) fn document_dimension_mismatch_rz_prescribed_rotations_prescribe(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::DocumentDimensionMismatchRzPrescribedRotationsPrescribe { f0: f0.into() } }
    }

    /// `document/dimension-mismatch`: a two-dimensional document cannot apply an mx or my moment (node `{node}`); set dimension to 3 first
    pub(crate) fn document_dimension_mismatch_mx_my_moment_apply(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::DocumentDimensionMismatchMxMyMomentApply { f0: f0.into() } }
    }

    /// `document/dimension-mismatch`: beam3d element `{}` requires a three-dimensional document
    pub(crate) fn document_dimension_mismatch_beam3d_three_dimensional_document(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::DocumentDimensionMismatchBeam3dThreeDimensionalDocument { f0: f0.into() } }
    }

    /// `document/invalid-gravity`: gravity acceleration g components must be finite
    pub(crate) fn document_invalid_gravity() -> Self {
        Self { kind: ErrorKind::DocumentInvalidGravity {} }
    }

    /// `document/parse`: cannot parse .ocae JSON: {error}
    pub(crate) fn document_parse(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::DocumentParse { f0: f0.into() } }
    }

    /// `document/serialize`: cannot serialize the library: {error}
    pub(crate) fn document_serialize_library_serialize_error(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::DocumentSerializeLibrarySerializeError { f0: f0.into() } }
    }

    /// `document/serialize`: cannot serialize document: {error}
    pub(crate) fn document_serialize_document_serialize_error(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::DocumentSerializeDocumentSerializeError { f0: f0.into() } }
    }

    /// `document/serialize`: cannot serialize result: {error}
    pub(crate) fn document_serialize_result_serialize_error(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::DocumentSerializeResultSerializeError { f0: f0.into() } }
    }

    /// `document/serialize`: cannot serialize heat result: {error}
    pub(crate) fn document_serialize_heat_result_serialize_error(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::DocumentSerializeHeatResultSerializeError { f0: f0.into() } }
    }

    /// `document/serialize`: cannot serialize modal result: {error}
    pub(crate) fn document_serialize_modal_result_serialize_error(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::DocumentSerializeModalResultSerializeError { f0: f0.into() } }
    }

    /// `document/serialize`: cannot serialize buckling result: {error}
    pub(crate) fn document_serialize_buckling_result_serialize_error(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::DocumentSerializeBucklingResultSerializeError { f0: f0.into() } }
    }

    /// `document/serialize`: cannot serialize buckling combination result: {error}
    pub(crate) fn document_serialize_buckling_combination_result_serialize(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::DocumentSerializeBucklingCombinationResultSerialize { f0: f0.into() } }
    }

    /// `document/serialize`: cannot serialize internal force result: {error}
    pub(crate) fn document_serialize_internal_force_result_serialize(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::DocumentSerializeInternalForceResultSerialize { f0: f0.into() } }
    }

    /// `document/serialize`: cannot serialize reaction summary: {error}
    pub(crate) fn document_serialize_reaction_summary_serialize_error(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::DocumentSerializeReactionSummarySerializeError { f0: f0.into() } }
    }

    /// `document/serialize`: cannot serialize stress result: {error}
    pub(crate) fn document_serialize_stress_result_serialize_error(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::DocumentSerializeStressResultSerializeError { f0: f0.into() } }
    }

    /// `document/serialize`: cannot serialize deflection result: {error}
    pub(crate) fn document_serialize_deflection_result_serialize_error(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::DocumentSerializeDeflectionResultSerializeError { f0: f0.into() } }
    }

    /// `document/serialize`: cannot serialize influence line result: {error}
    pub(crate) fn document_serialize_influence_line_result_serialize(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::DocumentSerializeInfluenceLineResultSerialize { f0: f0.into() } }
    }

    /// `document/serialize`: cannot serialize influence line train result: {error}
    pub(crate) fn document_serialize_train_influence_line_result(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::DocumentSerializeTrainInfluenceLineResult { f0: f0.into() } }
    }

    /// `document/serialize`: cannot serialize nodal stress result: {error}
    pub(crate) fn document_serialize_nodal_stress_result_serialize(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::DocumentSerializeNodalStressResultSerialize { f0: f0.into() } }
    }

    /// `document/serialize`: cannot serialize load-case summary: {error}
    pub(crate) fn document_serialize_load_case_summary_serialize(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::DocumentSerializeLoadCaseSummarySerialize { f0: f0.into() } }
    }

    /// `document/serialize`: cannot serialize model summary: {error}
    pub(crate) fn document_serialize_model_summary_serialize_error(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::DocumentSerializeModelSummarySerializeError { f0: f0.into() } }
    }

    /// `document/serialize`: cannot serialize combination result: {error}
    pub(crate) fn document_serialize_combination_result_serialize_error(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::DocumentSerializeCombinationResultSerializeError { f0: f0.into() } }
    }

    /// `document/serialize`: cannot serialize envelope report: {error}
    pub(crate) fn document_serialize_envelope_report_serialize_error(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::DocumentSerializeEnvelopeReportSerializeError { f0: f0.into() } }
    }

    /// `document/serialize`: cannot serialize response-spectrum result: {error}
    pub(crate) fn document_serialize_spectrum_response_result_serialize(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::DocumentSerializeSpectrumResponseResultSerialize { f0: f0.into() } }
    }

    /// `document/serialize`: cannot serialize frequency-response result: {error}
    pub(crate) fn document_serialize_frequency_response_result_serialize(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::DocumentSerializeFrequencyResponseResultSerialize { f0: f0.into() } }
    }

    /// `document/serialize`: cannot serialize construction-stage result: {error}
    pub(crate) fn document_serialize_construction_stage_result_serialize(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::DocumentSerializeConstructionStageResultSerialize { f0: f0.into() } }
    }

    /// `document/serialize`: cannot serialize nonlinear result: {error}
    pub(crate) fn document_serialize_nonlinear_result_serialize_error(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::DocumentSerializeNonlinearResultSerializeError { f0: f0.into() } }
    }

    /// `document/serialize`: cannot serialize tension-only result: {error}
    pub(crate) fn document_serialize_tension_result_serialize_error(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::DocumentSerializeTensionResultSerializeError { f0: f0.into() } }
    }

    /// `document/serialize`: cannot serialize matrix report: {error}
    pub(crate) fn document_serialize_matrix_report_serialize_error(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::DocumentSerializeMatrixReportSerializeError { f0: f0.into() } }
    }

    /// `element/degenerate`: element `{id}` must not have identical start and end nodes
    pub(crate) fn element_degenerate_id_identical_start_end(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ElementDegenerateIdIdenticalStartEnd { f0: f0.into() } }
    }

    /// `element/degenerate`: element `{id}` needs at least one of `from` or `to` to reconnect
    pub(crate) fn element_degenerate_needs_reconnect_id(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ElementDegenerateNeedsReconnectId { f0: f0.into() } }
    }

    /// `element/degenerate`: merging `{from}` into `{into}` would collapse element `{}` to zero length
    pub(crate) fn element_degenerate_merging_would_collapse_zero(
        f0: impl Into<String>,
        f1: impl Into<String>,
        f2: impl Into<String>,
    ) -> Self {
        Self { kind: ErrorKind::ElementDegenerateMergingWouldCollapseZero { f0: f0.into(), f1: f1.into(), f2: f2.into() } }
    }

    /// `element/degenerate`: element `{}` must not have identical start and end nodes
    pub(crate) fn element_degenerate_identical_start_end_nodes(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ElementDegenerateIdenticalStartEndNodes { f0: f0.into() } }
    }

    /// `element/distributed-load-requires-beam`: element `{id}` is a truss element and cannot carry distributed load w; use a beam element instead
    pub(crate) fn element_distributed_load_requires_beam_instead_id_carry_w(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ElementDistributedLoadRequiresBeamInsteadIdCarryW { f0: f0.into() } }
    }

    /// `element/distributed-load-requires-beam`: element `{id}` is a truss element and cannot carry a distributed load span
    pub(crate) fn element_distributed_load_requires_beam_span_id_carry_truss(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ElementDistributedLoadRequiresBeamSpanIdCarryTruss { f0: f0.into() } }
    }

    /// `element/distributed-load-requires-beam`: element `{}` is a truss element; distributed load w can only be applied to beam elements
    pub(crate) fn element_distributed_load_requires_beam_applied_elements_w_beam(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ElementDistributedLoadRequiresBeamAppliedElementsWBeam { f0: f0.into() } }
    }

    /// `element/duplicate-id`: element `{id}` already exists
    pub(crate) fn element_duplicate_id(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ElementDuplicateId { f0: f0.into() } }
    }

    /// `element/gradient-requires-beam`: element `{id}` is a truss element and cannot carry a temperature gradient; use a beam element
    pub(crate) fn element_gradient_requires_beam_id_truss_carry_gradient(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ElementGradientRequiresBeamIdTrussCarryGradient { f0: f0.into() } }
    }

    /// `element/gradient-requires-beam`: temperature gradients are only implemented for two-dimensional beam elements (element `{}`)
    pub(crate) fn element_gradient_requires_beam_gradients_implemented_two_dimensional(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ElementGradientRequiresBeamGradientsImplementedTwoDimensional { f0: f0.into() } }
    }

    /// `element/inactive-dof`: degree-of-freedom slot {slot} does not exist in the active global system
    pub(crate) fn element_inactive_dof(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ElementInactiveDof { f0: f0.into() } }
    }

    /// `element/invalid-distributed-load`: distributed load w of element `{id}` must be finite
    pub(crate) fn element_invalid_distributed_load_w_id_distributed_load(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ElementInvalidDistributedLoadWIdDistributedLoad { f0: f0.into() } }
    }

    /// `element/invalid-distributed-load`: distributed load {name} of element `{id}` must be finite
    pub(crate) fn element_invalid_distributed_load_name_id_distributed_load(
        f0: impl Into<String>,
        f1: impl Into<String>,
    ) -> Self {
        Self { kind: ErrorKind::ElementInvalidDistributedLoadNameIdDistributedLoad { f0: f0.into(), f1: f1.into() } }
    }

    /// `element/invalid-distributed-load`: distributed load w of element `{}` must be finite
    pub(crate) fn element_invalid_distributed_load_w_distributed_load_finite(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ElementInvalidDistributedLoadWDistributedLoadFinite { f0: f0.into() } }
    }

    /// `element/invalid-distributed-load`: distributed load {name} of element `{}` must be finite
    pub(crate) fn element_invalid_distributed_load_name_distributed_load_finite(
        f0: impl Into<String>,
        f1: impl Into<String>,
    ) -> Self {
        Self { kind: ErrorKind::ElementInvalidDistributedLoadNameDistributedLoadFinite { f0: f0.into(), f1: f1.into() } }
    }

    /// `element/invalid-fraction`: split fraction of element `{id}` must be finite and strictly between 0 and 1 (currently {at})
    pub(crate) fn element_invalid_fraction_split_fraction_strictly_between(
        f0: impl Into<String>,
        f1: impl Into<String>,
    ) -> Self {
        Self { kind: ErrorKind::ElementInvalidFractionSplitFractionStrictlyBetween { f0: f0.into(), f1: f1.into() } }
    }

    /// `element/invalid-fraction`: splitting element `{id}` at {at} does not produce finite coordinates
    pub(crate) fn element_invalid_fraction_splitting_produce_coordinates_id(
        f0: impl Into<String>,
        f1: impl Into<String>,
    ) -> Self {
        Self { kind: ErrorKind::ElementInvalidFractionSplittingProduceCoordinatesId { f0: f0.into(), f1: f1.into() } }
    }

    /// `element/invalid-inertia`: beam element `{id}` inertia must be positive and finite (currently {value})
    pub(crate) fn element_invalid_inertia_value_beam_id_inertia(f0: impl Into<String>, f1: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ElementInvalidInertiaValueBeamIdInertia { f0: f0.into(), f1: f1.into() } }
    }

    /// `element/invalid-inertia`: beam element `{id}` requires an explicit positive inertia or a material section that provides one
    pub(crate) fn element_invalid_inertia_explicit_beam_material_section(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ElementInvalidInertiaExplicitBeamMaterialSection { f0: f0.into() } }
    }

    /// `element/invalid-inertia`: beam3d element `{id}` inertia must be positive and finite (currently {value})
    pub(crate) fn element_invalid_inertia_value_beam3d_id_inertia(f0: impl Into<String>, f1: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ElementInvalidInertiaValueBeam3dIdInertia { f0: f0.into(), f1: f1.into() } }
    }

    /// `element/invalid-inertia`: beam3d element `{id}` requires an explicit positive inertia or a material section that provides one
    pub(crate) fn element_invalid_inertia_explicit_material_section_provides(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ElementInvalidInertiaExplicitMaterialSectionProvides { f0: f0.into() } }
    }

    /// `element/invalid-inertia`: beam3d element `{id}` inertiaWeak must be positive and finite
    pub(crate) fn element_invalid_inertia_inertiaweak_beam3d_id_finite(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ElementInvalidInertiaInertiaweakBeam3dIdFinite { f0: f0.into() } }
    }

    /// `element/invalid-inertia`: beam element `{}` requires a positive finite inertia
    pub(crate) fn element_invalid_inertia_beam_finite_inertia_positive(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ElementInvalidInertiaBeamFiniteInertiaPositive { f0: f0.into() } }
    }

    /// `element/invalid-inertia`: beam element `{}` requires a positive finite inertia, or a material section that provides one
    pub(crate) fn element_invalid_inertia_beam_material_section_provides(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ElementInvalidInertiaBeamMaterialSectionProvides { f0: f0.into() } }
    }

    /// `element/invalid-inertia`: beam3d element `{}` requires a positive finite inertia, or a material section that provides one
    pub(crate) fn element_invalid_inertia_material_section_provides_beam3d(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ElementInvalidInertiaMaterialSectionProvidesBeam3d { f0: f0.into() } }
    }

    /// `element/invalid-inertia`: beam3d element `{}` inertiaWeak must be positive and finite
    pub(crate) fn element_invalid_inertia_inertiaweak_beam3d_finite_positive(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ElementInvalidInertiaInertiaweakBeam3dFinitePositive { f0: f0.into() } }
    }

    /// `element/invalid-load-span`: element `{id}` needs both `distributed_load_from` and `distributed_load_to`, or neither
    pub(crate) fn element_invalid_load_span_needs_neither_id_both(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ElementInvalidLoadSpanNeedsNeitherIdBoth { f0: f0.into() } }
    }

    /// `element/invalid-load-span`: load span of element `{id}` must satisfy 0 <= start < end <= 1 (currently {start}..{end})
    pub(crate) fn element_invalid_load_span_id_satisfy_span_start(
        f0: impl Into<String>,
        f1: impl Into<String>,
        f2: impl Into<String>,
    ) -> Self {
        Self { kind: ErrorKind::ElementInvalidLoadSpanIdSatisfySpanStart { f0: f0.into(), f1: f1.into(), f2: f2.into() } }
    }

    /// `element/invalid-load-span`: load span of element `{}` must satisfy 0 <= start < end <= 1 (currently {start}..{end})
    pub(crate) fn element_invalid_load_span_satisfy_span_start_end(
        f0: impl Into<String>,
        f1: impl Into<String>,
        f2: impl Into<String>,
    ) -> Self {
        Self { kind: ErrorKind::ElementInvalidLoadSpanSatisfySpanStartEnd { f0: f0.into(), f1: f1.into(), f2: f2.into() } }
    }

    /// `element/invalid-load-span`: element `{}` must declare both the start and the end fraction of a distributed load span
    pub(crate) fn element_invalid_load_span_declare_fraction_both_distributed(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ElementInvalidLoadSpanDeclareFractionBothDistributed { f0: f0.into() } }
    }

    /// `element/invalid-orientation`: orientation vector of element `{id}` must be finite
    pub(crate) fn element_invalid_orientation_id_finite_vector_orientation(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ElementInvalidOrientationIdFiniteVectorOrientation { f0: f0.into() } }
    }

    /// `element/invalid-orientation`: orientation vector of element `{id}` must not be zero
    pub(crate) fn element_invalid_orientation_zero_id_vector_orientation(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ElementInvalidOrientationZeroIdVectorOrientation { f0: f0.into() } }
    }

    /// `element/invalid-orientation`: orientation vector of element `{id}` must not be parallel to the member axis
    pub(crate) fn element_invalid_orientation_parallel_member_axis_id(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ElementInvalidOrientationParallelMemberAxisId { f0: f0.into() } }
    }

    /// `element/invalid-orientation`: orientation angle of element `{id}` must be finite
    pub(crate) fn element_invalid_orientation_angle_id_finite_orientation(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ElementInvalidOrientationAngleIdFiniteOrientation { f0: f0.into() } }
    }

    /// `element/invalid-orientation`: orientation vector must be finite
    pub(crate) fn element_invalid_orientation_finite_vector_orientation() -> Self {
        Self { kind: ErrorKind::ElementInvalidOrientationFiniteVectorOrientation {} }
    }

    /// `element/invalid-orientation`: orientation vector must not be zero
    pub(crate) fn element_invalid_orientation_zero_vector_orientation() -> Self {
        Self { kind: ErrorKind::ElementInvalidOrientationZeroVectorOrientation {} }
    }

    /// `element/invalid-orientation`: orientation vector must not be parallel to the member axis
    pub(crate) fn element_invalid_orientation_parallel_member_axis_vector() -> Self {
        Self { kind: ErrorKind::ElementInvalidOrientationParallelMemberAxisVector {} }
    }

    /// `element/invalid-orientation`: orientation angle must be finite
    pub(crate) fn element_invalid_orientation_angle_finite_orientation() -> Self {
        Self { kind: ErrorKind::ElementInvalidOrientationAngleFiniteOrientation {} }
    }

    /// `element/invalid-release`: release of element `{id}` must free at least one end; use `null` to remove it
    pub(crate) fn element_invalid_release(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ElementInvalidRelease { f0: f0.into() } }
    }

    /// `element/invalid-temperature`: temperature change of element `{id}` must be finite
    pub(crate) fn element_invalid_temperature(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ElementInvalidTemperature { f0: f0.into() } }
    }

    /// `element/invalid-temperature-gradient`: temperature gradient of element `{id}` must be finite
    pub(crate) fn element_invalid_temperature_gradient_id_temperature_gradient_finite(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ElementInvalidTemperatureGradientIdTemperatureGradientFinite { f0: f0.into() } }
    }

    /// `element/invalid-temperature-gradient`: temperature gradient of element `{}` must be finite
    pub(crate) fn element_invalid_temperature_gradient_temperature_gradient_finite(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ElementInvalidTemperatureGradientTemperatureGradientFinite { f0: f0.into() } }
    }

    /// `element/invalid-torsion`: beam3d element `{id}` torsion constant J must be positive and finite (currently {value})
    pub(crate) fn element_invalid_torsion_value_id_finite_beam3d(f0: impl Into<String>, f1: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ElementInvalidTorsionValueIdFiniteBeam3d { f0: f0.into(), f1: f1.into() } }
    }

    /// `element/invalid-torsion`: beam3d element `{id}` requires an explicit positive torsion constant J or a material section that provides one
    pub(crate) fn element_invalid_torsion_explicit_id_material_section(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ElementInvalidTorsionExplicitIdMaterialSection { f0: f0.into() } }
    }

    /// `element/invalid-torsion`: beam3d element `{}` requires a positive finite torsion constant J, or a material section that provides one
    pub(crate) fn element_invalid_torsion_finite_material_section_provides(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ElementInvalidTorsionFiniteMaterialSectionProvides { f0: f0.into() } }
    }

    /// `element/missing-distributed-load`: element `{id}` must declare a distributed load before its span can be limited
    pub(crate) fn element_missing_distributed_load(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ElementMissingDistributedLoad { f0: f0.into() } }
    }

    /// `element/release-requires-beam`: element `{id}` is a truss element and cannot have end releases; use a beam or beam3d element
    pub(crate) fn element_release_requires_beam(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ElementReleaseRequiresBeam { f0: f0.into() } }
    }

    /// `element/split-unsupported-load`: element `{id}` carries a partial-span distributed load that cannot be split losslessly
    pub(crate) fn element_split_unsupported_load_partial_span_distributed_load(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ElementSplitUnsupportedLoadPartialSpanDistributedLoad { f0: f0.into() } }
    }

    /// `element/split-unsupported-load`: element `{id}` carries a linearly varying distributed load that cannot be split losslessly
    pub(crate) fn element_split_unsupported_load_linearly_varying_distributed_load(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ElementSplitUnsupportedLoadLinearlyVaryingDistributedLoad { f0: f0.into() } }
    }

    /// `element/split-unsupported-load`: element `{id}` carries a through-depth temperature gradient that cannot be split losslessly
    pub(crate) fn element_split_unsupported_load_through_depth_temperature_gradient(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ElementSplitUnsupportedLoadThroughDepthTemperatureGradient { f0: f0.into() } }
    }

    /// `element/tension-only-requires-truss`: element `{id}` is a beam element and cannot be tension-only; the tension-only flag is limited to truss elements
    pub(crate) fn element_tension_only_requires_truss(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ElementTensionOnlyRequiresTruss { f0: f0.into() } }
    }

    /// `element/unknown-id`: unknown element `{id}`
    pub(crate) fn element_unknown_id_id(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ElementUnknownIdId { f0: f0.into() } }
    }

    /// `element/unknown-id`: unknown element `{track}`
    pub(crate) fn element_unknown_id_track(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ElementUnknownIdTrack { f0: f0.into() } }
    }

    /// `element/unknown-id`: unknown element `{element_id}`
    pub(crate) fn element_unknown_id_reason3(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ElementUnknownIdReason3 { f0: f0.into() } }
    }

    /// `element/unknown-id`: unknown element `{evaluated}`
    pub(crate) fn element_unknown_id_evaluated(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ElementUnknownIdEvaluated { f0: f0.into() } }
    }

    /// `element/unknown-node`: element `{id}` references unknown node `{from}`
    pub(crate) fn element_unknown_node_id_references_node(f0: impl Into<String>, f1: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ElementUnknownNodeIdReferencesNode { f0: f0.into(), f1: f1.into() } }
    }

    /// `element/unknown-node`: element `{id}` references unknown node `{to}`
    pub(crate) fn element_unknown_node_reason2(f0: impl Into<String>, f1: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ElementUnknownNodeReason2 { f0: f0.into(), f1: f1.into() } }
    }

    /// `element/unknown-node`: element `{id}` references unknown node `{}`
    pub(crate) fn element_unknown_node_reason3(f0: impl Into<String>, f1: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ElementUnknownNodeReason3 { f0: f0.into(), f1: f1.into() } }
    }

    /// `element/unknown-node`: element `{}` references unknown node `{}`
    pub(crate) fn element_unknown_node_references_node(f0: impl Into<String>, f1: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ElementUnknownNodeReferencesNode { f0: f0.into(), f1: f1.into() } }
    }

    /// `element/unknown-node`: element `{}` references an unknown node
    pub(crate) fn element_unknown_node_reason5(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ElementUnknownNodeReason5 { f0: f0.into() } }
    }

    /// `element/zero-length`: moving node `{id}` would collapse element `{}` to zero length
    pub(crate) fn element_zero_length_moving_node_would_collapse(f0: impl Into<String>, f1: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ElementZeroLengthMovingNodeWouldCollapse { f0: f0.into(), f1: f1.into() } }
    }

    /// `element/zero-length`: element `{id}` has zero length
    pub(crate) fn element_zero_length_id_zero_length(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ElementZeroLengthIdZeroLength { f0: f0.into() } }
    }

    /// `element/zero-length`: splitting element `{id}` at {at} would collapse a segment to zero length
    pub(crate) fn element_zero_length_splitting_segment_would_collapse(f0: impl Into<String>, f1: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ElementZeroLengthSplittingSegmentWouldCollapse { f0: f0.into(), f1: f1.into() } }
    }

    /// `element/zero-length`: element `{}` has zero length
    pub(crate) fn element_zero_length_zero_length(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ElementZeroLengthZeroLength { f0: f0.into() } }
    }

    /// `export/invalid-contour`: unsupported contour quantity `{other}`; valid values are `axial`, `shear`, `moment` or `displacement`
    pub(crate) fn export_invalid_contour_unsupported_quantity_other_valid(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ExportInvalidContourUnsupportedQuantityOtherValid { f0: f0.into() } }
    }

    /// `export/invalid-contour`: the contour option only applies to SVG and PDF export, not `{}`
    pub(crate) fn export_invalid_contour_option_applies_svg_pdf(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ExportInvalidContourOptionAppliesSvgPdf { f0: f0.into() } }
    }

    /// `export/invalid-drawing`: unsupported drawing kind `{other}`; valid values are `forces`, `shear`, `moment`, `displacement`, `reactions`, `overlay`, `modal`, `envelope` or `summary`
    pub(crate) fn export_invalid_drawing_unsupported_kind_other_valid(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ExportInvalidDrawingUnsupportedKindOtherValid { f0: f0.into() } }
    }

    /// `export/invalid-drawing`: the drawing option only applies to SVG and PDF export, not `{}`
    pub(crate) fn export_invalid_drawing_option_applies_pdf_svg(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ExportInvalidDrawingOptionAppliesPdfSvg { f0: f0.into() } }
    }

    /// `export/invalid-drawing`: the drawing and contour options cannot be combined in one SVG export
    pub(crate) fn export_invalid_drawing_contour_options_combined_svg() -> Self {
        Self { kind: ErrorKind::ExportInvalidDrawingContourOptionsCombinedSvg {} }
    }

    /// `export/invalid-model`: node coordinates must be finite before an SVG can be drawn
    pub(crate) fn export_invalid_model_coordinates_finite_drawn_svg() -> Self {
        Self { kind: ErrorKind::ExportInvalidModelCoordinatesFiniteDrawnSvg {} }
    }

    /// `export/invalid-model`: mode shapes must carry one entry per model node before an SVG can be drawn
    pub(crate) fn export_invalid_model_mode_shapes_carry_entry() -> Self {
        Self { kind: ErrorKind::ExportInvalidModelModeShapesCarryEntry {} }
    }

    /// `export/invalid-model`: SVG export cannot find node `{node}` for element `{element}`
    pub(crate) fn export_invalid_model_export_find_svg_node(f0: impl Into<String>, f1: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ExportInvalidModelExportFindSvgNode { f0: f0.into(), f1: f1.into() } }
    }

    /// `export/invalid-model`: VTK export cannot find node `{node}` for element `{element}`
    pub(crate) fn export_invalid_model_vtk_export_find_node(f0: impl Into<String>, f1: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ExportInvalidModelVtkExportFindNode { f0: f0.into(), f1: f1.into() } }
    }

    /// `export/invalid-scale`: the deformed-shape scale must be a finite positive number, but is {scale}
    pub(crate) fn export_invalid_scale(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ExportInvalidScale { f0: f0.into() } }
    }

    /// `export/mismatch`: solution nodes do not match the model nodes; cannot export
    pub(crate) fn export_mismatch_nodes_solution_match_model() -> Self {
        Self { kind: ErrorKind::ExportMismatchNodesSolutionMatchModel {} }
    }

    /// `export/mismatch`: solution element count does not match the model; cannot export
    pub(crate) fn export_mismatch_count_solution_match_model() -> Self {
        Self { kind: ErrorKind::ExportMismatchCountSolutionMatchModel {} }
    }

    /// `export/no-beam-diagram`: the model has no members, so there is no force diagram to draw
    pub(crate) fn export_no_beam_diagram_force_model_members_diagram() -> Self {
        Self { kind: ErrorKind::ExportNoBeamDiagramForceModelMembersDiagram {} }
    }

    /// `export/no-beam-diagram`: the model has no members, so there is no diagram to draw
    pub(crate) fn export_no_beam_diagram_model_members_diagram_draw() -> Self {
        Self { kind: ErrorKind::ExportNoBeamDiagramModelMembersDiagramDraw {} }
    }

    /// `export/no-envelope`: the envelope report has no member results to draw
    pub(crate) fn export_no_envelope() -> Self {
        Self { kind: ErrorKind::ExportNoEnvelope {} }
    }

    /// `export/no-modes`: the modal analysis produced no usable mode shape to draw
    pub(crate) fn export_no_modes() -> Self {
        Self { kind: ErrorKind::ExportNoModes {} }
    }

    /// `export/no-reactions`: the model has no supports, so there is no reaction to draw
    pub(crate) fn export_no_reactions() -> Self {
        Self { kind: ErrorKind::ExportNoReactions {} }
    }

    /// `export/no-solution`: the model has no nodes, so there is no displacement to draw
    pub(crate) fn export_no_solution_displacement_draw_model_nodes() -> Self {
        Self { kind: ErrorKind::ExportNoSolutionDisplacementDrawModelNodes {} }
    }

    /// `export/no-solution`: the model has no nodes, so there is no reaction to draw
    pub(crate) fn export_no_solution_reaction_draw_model_nodes() -> Self {
        Self { kind: ErrorKind::ExportNoSolutionReactionDrawModelNodes {} }
    }

    /// `export/no-solution`: the model has no nodes, so there is no shape to overlay
    pub(crate) fn export_no_solution_overlay_shape_model_nodes() -> Self {
        Self { kind: ErrorKind::ExportNoSolutionOverlayShapeModelNodes {} }
    }

    /// `export/no-solution`: the model has no nodes, so there is no mode shape to draw
    pub(crate) fn export_no_solution_mode_shape_draw_model() -> Self {
        Self { kind: ErrorKind::ExportNoSolutionModeShapeDrawModel {} }
    }

    /// `export/no-solution`: the model has no nodes, so there is no summary to draw
    pub(crate) fn export_no_solution_summary_draw_model_nodes() -> Self {
        Self { kind: ErrorKind::ExportNoSolutionSummaryDrawModelNodes {} }
    }

    /// `export/no-solution`: the model has no nodes, so there is no shape to draw
    pub(crate) fn export_no_solution_shape_draw_model_nodes() -> Self {
        Self { kind: ErrorKind::ExportNoSolutionShapeDrawModelNodes {} }
    }

    /// `file/exists`: file `{}` already exists; delete it or choose another path
    pub(crate) fn file_exists(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::FileExists { f0: f0.into() } }
    }

    /// `heat/invalid-ambient`: ambient temperature must be finite (currently {temperature:?})
    pub(crate) fn heat_invalid_ambient_ambient_temperature_finite(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::HeatInvalidAmbientAmbientTemperatureFinite { f0: f0.into() } }
    }

    /// `heat/invalid-ambient`: ambient temperature must be finite (currently {:?})
    pub(crate) fn heat_invalid_ambient_reason2(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::HeatInvalidAmbientReason2 { f0: f0.into() } }
    }

    /// `heat/invalid-convection`: convection coefficient of element `{id}` must be positive and finite (currently {:?})
    pub(crate) fn heat_invalid_convection_id_convection_coefficient_positive(
        f0: impl Into<String>,
        f1: impl Into<String>,
    ) -> Self {
        Self { kind: ErrorKind::HeatInvalidConvectionIdConvectionCoefficientPositive { f0: f0.into(), f1: f1.into() } }
    }

    /// `heat/invalid-convection`: convection coefficient of element `{id}` must be positive and finite (currently {convection:?})
    pub(crate) fn heat_invalid_convection_reason2(f0: impl Into<String>, f1: impl Into<String>) -> Self {
        Self { kind: ErrorKind::HeatInvalidConvectionReason2 { f0: f0.into(), f1: f1.into() } }
    }

    /// `heat/invalid-convection`: convection coefficient of element `{}` must be positive and finite (currently {coefficient})
    pub(crate) fn heat_invalid_convection_convection_coefficient_positive_finite(
        f0: impl Into<String>,
        f1: impl Into<String>,
    ) -> Self {
        Self { kind: ErrorKind::HeatInvalidConvectionConvectionCoefficientPositiveFinite { f0: f0.into(), f1: f1.into() } }
    }

    /// `heat/invalid-perimeter`: perimeter of element `{id}` must be positive and finite (currently {:?})
    pub(crate) fn heat_invalid_perimeter_id_perimeter_positive_finite(f0: impl Into<String>, f1: impl Into<String>) -> Self {
        Self { kind: ErrorKind::HeatInvalidPerimeterIdPerimeterPositiveFinite { f0: f0.into(), f1: f1.into() } }
    }

    /// `heat/invalid-perimeter`: perimeter of element `{id}` must be positive and finite (currently {perimeter:?})
    pub(crate) fn heat_invalid_perimeter_reason2(f0: impl Into<String>, f1: impl Into<String>) -> Self {
        Self { kind: ErrorKind::HeatInvalidPerimeterReason2 { f0: f0.into(), f1: f1.into() } }
    }

    /// `heat/invalid-perimeter`: perimeter of element `{}` must be positive and finite (currently {perimeter})
    pub(crate) fn heat_invalid_perimeter_perimeter_positive_finite(f0: impl Into<String>, f1: impl Into<String>) -> Self {
        Self { kind: ErrorKind::HeatInvalidPerimeterPerimeterPositiveFinite { f0: f0.into(), f1: f1.into() } }
    }

    /// `heat/missing-ambient`: surface convection requires a finite model ambient temperature
    pub(crate) fn heat_missing_ambient() -> Self {
        Self { kind: ErrorKind::HeatMissingAmbient {} }
    }

    /// `heat/missing-perimeter`: element `{}` declares convection but no perimeter
    pub(crate) fn heat_missing_perimeter(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::HeatMissingPerimeter { f0: f0.into() } }
    }

    /// `heat/no-fixed-temperature`: steady-state heat conduction requires at least one node with a fixed temperature
    pub(crate) fn heat_no_fixed_temperature_steady_state_node_heat() -> Self {
        Self { kind: ErrorKind::HeatNoFixedTemperatureSteadyStateNodeHeat {} }
    }

    /// `heat/no-fixed-temperature`: the conduction matrix is singular; every connected component needs at least one fixed temperature
    pub(crate) fn heat_no_fixed_temperature_matrix_singular_every_connected() -> Self {
        Self { kind: ErrorKind::HeatNoFixedTemperatureMatrixSingularEveryConnected {} }
    }

    /// `heat/no-fixed-temperature`: the temperature solution is not finite; check the fixed temperatures and heat flows
    pub(crate) fn heat_no_fixed_temperature_solution_finite_check_temperatures() -> Self {
        Self { kind: ErrorKind::HeatNoFixedTemperatureSolutionFiniteCheckTemperatures {} }
    }

    /// `import/abaqus-duplicate-element`: line {line}: element `{id}` is defined more than once
    pub(crate) fn import_abaqus_duplicate_element(f0: impl Into<String>, f1: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ImportAbaqusDuplicateElement { f0: f0.into(), f1: f1.into() } }
    }

    /// `import/abaqus-duplicate-node`: line {line}: node `{id}` is defined more than once
    pub(crate) fn import_abaqus_duplicate_node(f0: impl Into<String>, f1: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ImportAbaqusDuplicateNode { f0: f0.into(), f1: f1.into() } }
    }

    /// `import/abaqus-element-without-section`: line {}: element `{}` needs {required} that applies to it
    pub(crate) fn import_abaqus_element_without_section(
        f0: impl Into<String>,
        f1: impl Into<String>,
        f2: impl Into<String>,
    ) -> Self {
        Self { kind: ErrorKind::ImportAbaqusElementWithoutSection { f0: f0.into(), f1: f1.into(), f2: f2.into() } }
    }

    /// `import/abaqus-malformed-line`: line {line}: {}
    pub(crate) fn import_abaqus_malformed_line(f0: impl Into<String>, f1: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ImportAbaqusMalformedLine { f0: f0.into(), f1: f1.into() } }
    }

    /// `import/abaqus-no-nodes`: the input contains no `*Node` data
    pub(crate) fn import_abaqus_no_nodes() -> Self {
        Self { kind: ErrorKind::ImportAbaqusNoNodes {} }
    }

    /// `import/abaqus-unknown-element`: line {}: `*Dload` references unknown element or elset `{}`
    pub(crate) fn import_abaqus_unknown_element(f0: impl Into<String>, f1: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ImportAbaqusUnknownElement { f0: f0.into(), f1: f1.into() } }
    }

    /// `import/abaqus-unknown-material`: line {}: section `{}` references material `{name}` without `*Elastic` data
    pub(crate) fn import_abaqus_unknown_material(f0: impl Into<String>, f1: impl Into<String>, f2: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ImportAbaqusUnknownMaterial { f0: f0.into(), f1: f1.into(), f2: f2.into() } }
    }

    /// `import/abaqus-unknown-node`: line {line}: element `{id}` references unknown node `{node}`
    pub(crate) fn import_abaqus_unknown_node_id_references_line_node(
        f0: impl Into<String>,
        f1: impl Into<String>,
        f2: impl Into<String>,
    ) -> Self {
        Self { kind: ErrorKind::ImportAbaqusUnknownNodeIdReferencesLineNode { f0: f0.into(), f1: f1.into(), f2: f2.into() } }
    }

    /// `import/abaqus-unknown-node`: line {line}: `*{keyword}` references unknown node or node set `{target}`
    pub(crate) fn import_abaqus_unknown_node_keyword_references_set_target(
        f0: impl Into<String>,
        f1: impl Into<String>,
        f2: impl Into<String>,
    ) -> Self {
        Self {
            kind: ErrorKind::ImportAbaqusUnknownNodeKeywordReferencesSetTarget { f0: f0.into(), f1: f1.into(), f2: f2.into() },
        }
    }

    /// `import/abaqus-unknown-node`: line {line}: node set `{target}` contains unknown node `{id}`
    pub(crate) fn import_abaqus_unknown_node_contains_set_target_id(
        f0: impl Into<String>,
        f1: impl Into<String>,
        f2: impl Into<String>,
    ) -> Self {
        Self { kind: ErrorKind::ImportAbaqusUnknownNodeContainsSetTargetId { f0: f0.into(), f1: f1.into(), f2: f2.into() } }
    }

    /// `import/abaqus-unsupported-beam`: line {}: beam element `{}` cannot be represented in a three-dimensional document; B31 is two-dimensional only
    pub(crate) fn import_abaqus_unsupported_beam_beam_represented_three_dimensional(
        f0: impl Into<String>,
        f1: impl Into<String>,
    ) -> Self {
        Self { kind: ErrorKind::ImportAbaqusUnsupportedBeamBeamRepresentedThreeDimensional { f0: f0.into(), f1: f1.into() } }
    }

    /// `import/abaqus-unsupported-beam`: line {}: beam3d members are not produced by the Abaqus importer
    pub(crate) fn import_abaqus_unsupported_beam_beam3d_members_produced_abaqus(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ImportAbaqusUnsupportedBeamBeam3dMembersProducedAbaqus { f0: f0.into() } }
    }

    /// `import/abaqus-unsupported-beam-section`: line {}: beam section type `{section_type}` is not supported; use `RECT` or `CIRC`
    pub(crate) fn import_abaqus_unsupported_beam_section(f0: impl Into<String>, f1: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ImportAbaqusUnsupportedBeamSection { f0: f0.into(), f1: f1.into() } }
    }

    /// `import/abaqus-unsupported-element-type`: line {}: element type `{kind}` is not supported; supported types are C3D4, C3D8, C3D8R, T3D2 and B31
    pub(crate) fn import_abaqus_unsupported_element_type(f0: impl Into<String>, f1: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ImportAbaqusUnsupportedElementType { f0: f0.into(), f1: f1.into() } }
    }

    /// `import/abaqus-unsupported-include`: line {}: `*Include` is not supported (requested `{file}`); inline the included file
    pub(crate) fn import_abaqus_unsupported_include(f0: impl Into<String>, f1: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ImportAbaqusUnsupportedInclude { f0: f0.into(), f1: f1.into() } }
    }

    /// `influence/empty-train`: a moving load train requires at least one axle
    pub(crate) fn influence_empty_train() -> Self {
        Self { kind: ErrorKind::InfluenceEmptyTrain {} }
    }

    /// `influence/invalid-axle-load`: every axle load must be a finite force
    pub(crate) fn influence_invalid_axle_load() -> Self {
        Self { kind: ErrorKind::InfluenceInvalidAxleLoad {} }
    }

    /// `influence/invalid-component`: section component `{name}` is not defined for truss element `{element_id}`; only `axial` is supported
    pub(crate) fn influence_invalid_component(f0: impl Into<String>, f1: impl Into<String>) -> Self {
        Self { kind: ErrorKind::InfluenceInvalidComponent { f0: f0.into(), f1: f1.into() } }
    }

    /// `influence/invalid-position`: influence line section position must be finite and within [0, 1] (currently {position})
    pub(crate) fn influence_invalid_position(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::InfluenceInvalidPosition { f0: f0.into() } }
    }

    /// `influence/invalid-step`: the train sampling step must be finite and within (0, 1] as a fraction of the track length (currently {})
    pub(crate) fn influence_invalid_step(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::InfluenceInvalidStep { f0: f0.into() } }
    }

    /// `influence/loads-present`: influence line analysis requires an unloaded model; the influence line is the response to the moving unit load alone
    pub(crate) fn influence_loads_present() -> Self {
        Self { kind: ErrorKind::InfluenceLoadsPresent {} }
    }

    /// `influence/negative-spacing`: every axle spacing must be finite and non-negative
    pub(crate) fn influence_negative_spacing() -> Self {
        Self { kind: ErrorKind::InfluenceNegativeSpacing {} }
    }

    /// `influence/spacing-mismatch`: a train with {} axles requires exactly {} axle spacings, but {} were given
    pub(crate) fn influence_spacing_mismatch(f0: impl Into<String>, f1: impl Into<String>, f2: impl Into<String>) -> Self {
        Self { kind: ErrorKind::InfluenceSpacingMismatch { f0: f0.into(), f1: f1.into(), f2: f2.into() } }
    }

    /// `influence/track-not-beam`: influence line track `{track}` must be a beam element, but it is a `{}` element
    pub(crate) fn influence_track_not_beam(f0: impl Into<String>, f1: impl Into<String>) -> Self {
        Self { kind: ErrorKind::InfluenceTrackNotBeam { f0: f0.into(), f1: f1.into() } }
    }

    /// `io/read`: cannot read `{}`: {error}
    pub(crate) fn io_read(f0: impl Into<String>, f1: impl Into<String>) -> Self {
        Self { kind: ErrorKind::IoRead { f0: f0.into(), f1: f1.into() } }
    }

    /// `io/write`: cannot create directory `{}`: {error}
    pub(crate) fn io_write_create_directory_error(f0: impl Into<String>, f1: impl Into<String>) -> Self {
        Self { kind: ErrorKind::IoWriteCreateDirectoryError { f0: f0.into(), f1: f1.into() } }
    }

    /// `io/write`: cannot write `{}`: {error}
    pub(crate) fn io_write_write_error(f0: impl Into<String>, f1: impl Into<String>) -> Self {
        Self { kind: ErrorKind::IoWriteWriteError { f0: f0.into(), f1: f1.into() } }
    }

    /// `io/write`: cannot create export directory `{}`: {error}
    pub(crate) fn io_write_export_create_directory_error(f0: impl Into<String>, f1: impl Into<String>) -> Self {
        Self { kind: ErrorKind::IoWriteExportCreateDirectoryError { f0: f0.into(), f1: f1.into() } }
    }

    /// `load/invalid-heat`: heat flow of node `{id}` must be finite (currently {heat})
    pub(crate) fn load_invalid_heat_id_heat_flow_node(f0: impl Into<String>, f1: impl Into<String>) -> Self {
        Self { kind: ErrorKind::LoadInvalidHeatIdHeatFlowNode { f0: f0.into(), f1: f1.into() } }
    }

    /// `load/invalid-heat`: heat flow of node `{}` must be finite (currently {})
    pub(crate) fn load_invalid_heat_heat_flow_node_finite(f0: impl Into<String>, f1: impl Into<String>) -> Self {
        Self { kind: ErrorKind::LoadInvalidHeatHeatFlowNodeFinite { f0: f0.into(), f1: f1.into() } }
    }

    /// `load/unknown-load`: load pattern `{pattern}` has no load entry for node `{node}`
    pub(crate) fn load_unknown_load_pattern_load_entry_node(f0: impl Into<String>, f1: impl Into<String>) -> Self {
        Self { kind: ErrorKind::LoadUnknownLoadPatternLoadEntryNode { f0: f0.into(), f1: f1.into() } }
    }

    /// `load/unknown-load`: node `{node}` has no load entry to remove
    pub(crate) fn load_unknown_load_remove_node_load_entry(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::LoadUnknownLoadRemoveNodeLoadEntry { f0: f0.into() } }
    }

    /// `load/unknown-node`: load references unknown node `{node}`
    pub(crate) fn load_unknown_node(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::LoadUnknownNode { f0: f0.into() } }
    }

    /// `material/invalid`: E and A of material `{}` must be positive (currently E={}, A={})
    pub(crate) fn material_invalid_material_e_positive(
        f0: impl Into<String>,
        f1: impl Into<String>,
        f2: impl Into<String>,
    ) -> Self {
        Self { kind: ErrorKind::MaterialInvalidMaterialEPositive { f0: f0.into(), f1: f1.into(), f2: f2.into() } }
    }

    /// `material/invalid`: cross-sectional area of element `{}` must be positive and finite (currently {area})
    pub(crate) fn material_invalid_cross_sectional_area_finite(f0: impl Into<String>, f1: impl Into<String>) -> Self {
        Self { kind: ErrorKind::MaterialInvalidCrossSectionalAreaFinite { f0: f0.into(), f1: f1.into() } }
    }

    /// `material/invalid`: effective area of element `{}` must be positive and finite (currently {area})
    pub(crate) fn material_invalid_effective_area_finite_positive(f0: impl Into<String>, f1: impl Into<String>) -> Self {
        Self { kind: ErrorKind::MaterialInvalidEffectiveAreaFinitePositive { f0: f0.into(), f1: f1.into() } }
    }

    /// `material/invalid`: E of element `{}` must be a positive finite value
    pub(crate) fn material_invalid_e_value_finite_positive(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::MaterialInvalidEValueFinitePositive { f0: f0.into() } }
    }

    /// `material/invalid`: A of element `{}` must be a positive finite value
    pub(crate) fn material_invalid_value_finite_positive(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::MaterialInvalidValueFinitePositive { f0: f0.into() } }
    }

    /// `material/invalid-allowable-stress`: allowable stress must be positive and finite (currently {:?})
    pub(crate) fn material_invalid_allowable_stress(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::MaterialInvalidAllowableStress { f0: f0.into() } }
    }

    /// `material/invalid-alpha`: coefficient of thermal expansion alpha must be finite (currently {:?})
    pub(crate) fn material_invalid_alpha(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::MaterialInvalidAlpha { f0: f0.into() } }
    }

    /// `material/invalid-conductivity`: thermal conductivity must be positive and finite (currently {:?})
    pub(crate) fn material_invalid_conductivity_thermal_conductivity_positive_finite(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::MaterialInvalidConductivityThermalConductivityPositiveFinite { f0: f0.into() } }
    }

    /// `material/invalid-conductivity`: heat-conduction analysis requires a positive finite thermal conductivity (currently {other:?})
    pub(crate) fn material_invalid_conductivity_heat_conduction_analysis_other(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::MaterialInvalidConductivityHeatConductionAnalysisOther { f0: f0.into() } }
    }

    /// `material/invalid-density`: material density must be finite and non-negative (currently {})
    pub(crate) fn material_invalid_density_material_finite_non_negative(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::MaterialInvalidDensityMaterialFiniteNonNegative { f0: f0.into() } }
    }

    /// `material/invalid-density`: modal analysis requires a positive mass density or at least one positive nodal mass (density is {})
    pub(crate) fn material_invalid_density_modal_analysis_nodal_positive(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::MaterialInvalidDensityModalAnalysisNodalPositive { f0: f0.into() } }
    }

    /// `material/invalid-density`: the model summary requires a finite non-negative mass density (currently {density})
    pub(crate) fn material_invalid_density_model_summary_finite_non(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::MaterialInvalidDensityModelSummaryFiniteNon { f0: f0.into() } }
    }

    /// `material/invalid-density`: gravity requires a positive mass density (currently {density})
    pub(crate) fn material_invalid_density_gravity_positive_mass_density(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::MaterialInvalidDensityGravityPositiveMassDensity { f0: f0.into() } }
    }

    /// `material/invalid-poisson`: material Poisson's ratio must be finite and inside (-1, 0.5) (currently {ratio})
    pub(crate) fn material_invalid_poisson(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::MaterialInvalidPoisson { f0: f0.into() } }
    }

    /// `material/invalid-section`: i-section flange thickness must be smaller than half the depth
    pub(crate) fn material_invalid_section_i_depth_half_flange() -> Self {
        Self { kind: ErrorKind::MaterialInvalidSectionIDepthHalfFlange {} }
    }

    /// `material/invalid-section`: i-section web thickness must be smaller than the flange width
    pub(crate) fn material_invalid_section_i_web_width_flange() -> Self {
        Self { kind: ErrorKind::MaterialInvalidSectionIWebWidthFlange {} }
    }

    /// `material/invalid-section`: box section wall thickness must be smaller than half of the width and half of the height
    pub(crate) fn material_invalid_section_box_wall_height_half() -> Self {
        Self { kind: ErrorKind::MaterialInvalidSectionBoxWallHeightHalf {} }
    }

    /// `material/invalid-section`: tube outer diameter must be greater than its inner diameter
    pub(crate) fn material_invalid_section_tube_outer_diameter_greater() -> Self {
        Self { kind: ErrorKind::MaterialInvalidSectionTubeOuterDiameterGreater {} }
    }

    /// `material/invalid-section`: channel section flange thickness must be smaller than half the depth
    pub(crate) fn material_invalid_section_channel_depth_half_flange() -> Self {
        Self { kind: ErrorKind::MaterialInvalidSectionChannelDepthHalfFlange {} }
    }

    /// `material/invalid-section`: channel section web thickness must be smaller than the flange width
    pub(crate) fn material_invalid_section_channel_web_width_flange() -> Self {
        Self { kind: ErrorKind::MaterialInvalidSectionChannelWebWidthFlange {} }
    }

    /// `material/invalid-section`: {shape} section `{name}` must be positive and finite (currently {value})
    pub(crate) fn material_invalid_section_shape_name_positive_finite(
        f0: impl Into<String>,
        f1: impl Into<String>,
        f2: impl Into<String>,
    ) -> Self {
        Self { kind: ErrorKind::MaterialInvalidSectionShapeNamePositiveFinite { f0: f0.into(), f1: f1.into(), f2: f2.into() } }
    }

    /// `material/invalid-shear`: material shear modulus must be positive and finite (currently {value})
    pub(crate) fn material_invalid_shear_material_value_shear_modulus(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::MaterialInvalidShearMaterialValueShearModulus { f0: f0.into() } }
    }

    /// `material/invalid-shear`: the derived shear modulus must be positive and finite; supply an explicit shear modulus
    pub(crate) fn material_invalid_shear_derived_supply_explicit_shear() -> Self {
        Self { kind: ErrorKind::MaterialInvalidShearDerivedSupplyExplicitShear {} }
    }

    /// `material/missing-alpha`: element `{}` declares a temperature change but the material does not define a finite coefficient of thermal expansion (alpha)
    pub(crate) fn material_missing_alpha_change_declares_temperature_material(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::MaterialMissingAlphaChangeDeclaresTemperatureMaterial { f0: f0.into() } }
    }

    /// `material/missing-alpha`: element `{}` declares a temperature gradient but the material does not define a finite coefficient of thermal expansion (alpha)
    pub(crate) fn material_missing_alpha_gradient_declares_temperature_material(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::MaterialMissingAlphaGradientDeclaresTemperatureMaterial { f0: f0.into() } }
    }

    /// `material/missing-section`: stress recovery for beam elements requires a parametric material section (`material.section`) to provide the extreme-fibre distance
    pub(crate) fn material_missing_section_elements_provide_extreme_fibre() -> Self {
        Self { kind: ErrorKind::MaterialMissingSectionElementsProvideExtremeFibre {} }
    }

    /// `material/missing-section`: beam element `{}` needs a parametric material section for stress recovery
    pub(crate) fn material_missing_section_needs_beam_parametric_stress(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::MaterialMissingSectionNeedsBeamParametricStress { f0: f0.into() } }
    }

    /// `material/missing-section`: element `{}` declares a temperature gradient but the material does not define a section depth
    pub(crate) fn material_missing_section_declares_temperature_gradient_define(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::MaterialMissingSectionDeclaresTemperatureGradientDefine { f0: f0.into() } }
    }

    /// `material/unknown-preset`: unknown material preset `{name}`; valid presets are {available}
    pub(crate) fn material_unknown_preset(f0: impl Into<String>, f1: impl Into<String>) -> Self {
        Self { kind: ErrorKind::MaterialUnknownPreset { f0: f0.into(), f1: f1.into() } }
    }

    /// `modal/no-modes`: modal analysis returned no positive eigenvalue for the frequency response
    pub(crate) fn modal_no_modes() -> Self {
        Self { kind: ErrorKind::ModalNoModes {} }
    }

    /// `modal/zero-mass`: degree of freedom {row_dof} has zero mass; modal analysis is not possible
    pub(crate) fn modal_zero_mass_row_degree_freedom_dof(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ModalZeroMassRowDegreeFreedomDof { f0: f0.into() } }
    }

    /// `modal/zero-mass`: degree of freedom {column_dof} has zero mass; modal analysis is not possible
    pub(crate) fn modal_zero_mass_column_degree_freedom_dof(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ModalZeroMassColumnDegreeFreedomDof { f0: f0.into() } }
    }

    /// `model/mechanism`: free stiffness matrix is singular (pivot near zero); the structure is under-constrained or contains a mechanism
    pub(crate) fn model_mechanism_pivot_near_zero_stiffness() -> Self {
        Self { kind: ErrorKind::ModelMechanismPivotNearZeroStiffness {} }
    }

    /// `model/mechanism`: solution contains non-finite values; the structure is numerically singular
    pub(crate) fn model_mechanism_solution_non_finite_values() -> Self {
        Self { kind: ErrorKind::ModelMechanismSolutionNonFiniteValues {} }
    }

    /// `model/mechanism`: no free degrees of freedom available for modal analysis
    pub(crate) fn model_mechanism_modal_degrees_freedom_available() -> Self {
        Self { kind: ErrorKind::ModelMechanismModalDegreesFreedomAvailable {} }
    }

    /// `model/mechanism`: no unconstrained degrees of freedom are available for buckling analysis
    pub(crate) fn model_mechanism_unconstrained_buckling_degrees_freedom() -> Self {
        Self { kind: ErrorKind::ModelMechanismUnconstrainedBucklingDegreesFreedom {} }
    }

    /// `model/mechanism`: the free stiffness matrix is not positive definite: the structure is under-constrained or contains a mechanism, so buckling analysis cannot proceed
    pub(crate) fn model_mechanism_positive_definite_proceed_stiffness() -> Self {
        Self { kind: ErrorKind::ModelMechanismPositiveDefiniteProceedStiffness {} }
    }

    /// `model/mechanism`: no free degrees of freedom available for nonlinear analysis
    pub(crate) fn model_mechanism_nonlinear_degrees_freedom_available() -> Self {
        Self { kind: ErrorKind::ModelMechanismNonlinearDegreesFreedomAvailable {} }
    }

    /// `model/no-elements`: the model requires at least 1 element
    pub(crate) fn model_no_elements() -> Self {
        Self { kind: ErrorKind::ModelNoElements {} }
    }

    /// `model/no-nodes`: the model requires at least 1 node
    pub(crate) fn model_no_nodes() -> Self {
        Self { kind: ErrorKind::ModelNoNodes {} }
    }

    /// `node/duplicate-id`: node `{id}` already exists
    pub(crate) fn node_duplicate_id(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::NodeDuplicateId { f0: f0.into() } }
    }

    /// `node/invalid-coordinate`: node `{id}` needs at least one of x, y or z to move
    pub(crate) fn node_invalid_coordinate_needs_move_id_x(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::NodeInvalidCoordinateNeedsMoveIdX { f0: f0.into() } }
    }

    /// `node/invalid-coordinate`: coordinates of node `{id}` must be finite (x={x}, y={y}, z={z})
    pub(crate) fn node_invalid_coordinate_coordinates_id_finite_x(
        f0: impl Into<String>,
        f1: impl Into<String>,
        f2: impl Into<String>,
        f3: impl Into<String>,
    ) -> Self {
        Self {
            kind: ErrorKind::NodeInvalidCoordinateCoordinatesIdFiniteX {
                f0: f0.into(),
                f1: f1.into(),
                f2: f2.into(),
                f3: f3.into(),
            },
        }
    }

    /// `node/invalid-coordinate`: node `{}` must have finite coordinates before a summary can be produced
    pub(crate) fn node_invalid_coordinate_summary_produced_finite_coordinates(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::NodeInvalidCoordinateSummaryProducedFiniteCoordinates { f0: f0.into() } }
    }

    /// `node/invalid-mass`: mass of node `{id}` must be finite and non-negative (currently {mass})
    pub(crate) fn node_invalid_mass_id_mass_node_finite(f0: impl Into<String>, f1: impl Into<String>) -> Self {
        Self { kind: ErrorKind::NodeInvalidMassIdMassNodeFinite { f0: f0.into(), f1: f1.into() } }
    }

    /// `node/invalid-mass`: mass of node `{}` must be finite and non-negative (currently {})
    pub(crate) fn node_invalid_mass_mass_node_finite_non(f0: impl Into<String>, f1: impl Into<String>) -> Self {
        Self { kind: ErrorKind::NodeInvalidMassMassNodeFiniteNon { f0: f0.into(), f1: f1.into() } }
    }

    /// `node/invalid-temperature`: fixed temperature of node `{id}` must be finite
    pub(crate) fn node_invalid_temperature_id_fixed_temperature_node(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::NodeInvalidTemperatureIdFixedTemperatureNode { f0: f0.into() } }
    }

    /// `node/invalid-temperature`: fixed temperature of node `{}` must be finite
    pub(crate) fn node_invalid_temperature_fixed_temperature_node_finite(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::NodeInvalidTemperatureFixedTemperatureNodeFinite { f0: f0.into() } }
    }

    /// `node/merge-invalid`: a node cannot be merged into itself (`{from}`)
    pub(crate) fn node_merge_invalid(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::NodeMergeInvalid { f0: f0.into() } }
    }

    /// `node/referenced-by-element`: node `{id}` is used by element `{}`; remove the element first
    pub(crate) fn node_referenced_by_element(f0: impl Into<String>, f1: impl Into<String>) -> Self {
        Self { kind: ErrorKind::NodeReferencedByElement { f0: f0.into(), f1: f1.into() } }
    }

    /// `node/referenced-by-load`: node `{id}` still has a load entry; remove the load first
    pub(crate) fn node_referenced_by_load(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::NodeReferencedByLoad { f0: f0.into() } }
    }

    /// `node/referenced-by-support`: node `{id}` still has a support entry; remove the support first
    pub(crate) fn node_referenced_by_support(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::NodeReferencedBySupport { f0: f0.into() } }
    }

    /// `node/unknown-id`: unknown node `{id}`
    pub(crate) fn node_unknown_id_id_node(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::NodeUnknownIdIdNode { f0: f0.into() } }
    }

    /// `node/unknown-id`: unknown node `{from}`
    pub(crate) fn node_unknown_id_node(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::NodeUnknownIdNode { f0: f0.into() } }
    }

    /// `node/unknown-id`: unknown node `{into}`
    pub(crate) fn node_unknown_id_reason3(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::NodeUnknownIdReason3 { f0: f0.into() } }
    }

    /// `node/unknown-id`: unknown node `{node}`
    pub(crate) fn node_unknown_id_reason4(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::NodeUnknownIdReason4 { f0: f0.into() } }
    }

    /// `pattern/invalid-name`: a load pattern requires a non-empty name
    pub(crate) fn pattern_invalid_name() -> Self {
        Self { kind: ErrorKind::PatternInvalidName {} }
    }

    /// `pattern/unknown-pattern`: no load pattern `{name}` exists
    pub(crate) fn pattern_unknown_pattern(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::PatternUnknownPattern { f0: f0.into() } }
    }

    /// `result/no-reaction`: node `{node}` has no support reaction
    pub(crate) fn result_no_reaction(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ResultNoReaction { f0: f0.into() } }
    }

    /// `result/unknown-element`: the solution has no element `{id}`
    pub(crate) fn result_unknown_element(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ResultUnknownElement { f0: f0.into() } }
    }

    /// `result/unknown-node`: the solution has no node `{id}`
    pub(crate) fn result_unknown_node(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::ResultUnknownNode { f0: f0.into() } }
    }

    /// `section/invalid-dimensions`: i section flange thickness must be smaller than half the height (tf={flange_thickness}, h={height})
    pub(crate) fn section_invalid_dimensions_i_tf_half_flange(f0: impl Into<String>, f1: impl Into<String>) -> Self {
        Self { kind: ErrorKind::SectionInvalidDimensionsITfHalfFlange { f0: f0.into(), f1: f1.into() } }
    }

    /// `section/invalid-dimensions`: i section web thickness must be smaller than the flange width (tw={web_thickness}, b={flange_width})
    pub(crate) fn section_invalid_dimensions_i_web_tw_b(f0: impl Into<String>, f1: impl Into<String>) -> Self {
        Self { kind: ErrorKind::SectionInvalidDimensionsIWebTwB { f0: f0.into(), f1: f1.into() } }
    }

    /// `section/invalid-dimensions`: rectangular tube wall thickness must be smaller than half of the width and half of the height (t={wall}, b={width}, h={height})
    pub(crate) fn section_invalid_dimensions_rectangular_tube_wall_half(
        f0: impl Into<String>,
        f1: impl Into<String>,
        f2: impl Into<String>,
    ) -> Self {
        Self {
            kind: ErrorKind::SectionInvalidDimensionsRectangularTubeWallHalf { f0: f0.into(), f1: f1.into(), f2: f2.into() },
        }
    }

    /// `section/invalid-dimensions`: channel section flange thickness must be smaller than half the height (tf={flange_thickness}, h={height})
    pub(crate) fn section_invalid_dimensions_channel_tf_half_flange(f0: impl Into<String>, f1: impl Into<String>) -> Self {
        Self { kind: ErrorKind::SectionInvalidDimensionsChannelTfHalfFlange { f0: f0.into(), f1: f1.into() } }
    }

    /// `section/invalid-dimensions`: channel section web thickness must be smaller than the flange width (tw={web_thickness}, b={flange_width})
    pub(crate) fn section_invalid_dimensions_channel_web_tw_b(f0: impl Into<String>, f1: impl Into<String>) -> Self {
        Self { kind: ErrorKind::SectionInvalidDimensionsChannelWebTwB { f0: f0.into(), f1: f1.into() } }
    }

    /// `section/invalid-dimensions`: angle section thickness must be smaller than the height and the width (t={thickness}, h={height}, w={width})
    pub(crate) fn section_invalid_dimensions_angle_w_height_width(
        f0: impl Into<String>,
        f1: impl Into<String>,
        f2: impl Into<String>,
    ) -> Self {
        Self { kind: ErrorKind::SectionInvalidDimensionsAngleWHeightWidth { f0: f0.into(), f1: f1.into(), f2: f2.into() } }
    }

    /// `section/invalid-dimensions`: t section flange thickness must be smaller than the height (tf={flange_thickness}, h={height})
    pub(crate) fn section_invalid_dimensions_tf_t_flange_height(f0: impl Into<String>, f1: impl Into<String>) -> Self {
        Self { kind: ErrorKind::SectionInvalidDimensionsTfTFlangeHeight { f0: f0.into(), f1: f1.into() } }
    }

    /// `section/invalid-dimensions`: t section web thickness must be smaller than the flange width (tw={web_thickness}, b={width})
    pub(crate) fn section_invalid_dimensions_web_tw_b_t(f0: impl Into<String>, f1: impl Into<String>) -> Self {
        Self { kind: ErrorKind::SectionInvalidDimensionsWebTwBT { f0: f0.into(), f1: f1.into() } }
    }

    /// `section/invalid-dimensions`: z section thickness must be smaller than the width (t={thickness}, w={width})
    pub(crate) fn section_invalid_dimensions_z_w_width_t(f0: impl Into<String>, f1: impl Into<String>) -> Self {
        Self { kind: ErrorKind::SectionInvalidDimensionsZWWidthT { f0: f0.into(), f1: f1.into() } }
    }

    /// `section/invalid-dimensions`: z section thickness must be smaller than half the height (t={thickness}, h={height})
    pub(crate) fn section_invalid_dimensions_z_half_height_t(f0: impl Into<String>, f1: impl Into<String>) -> Self {
        Self { kind: ErrorKind::SectionInvalidDimensionsZHalfHeightT { f0: f0.into(), f1: f1.into() } }
    }

    /// `section/invalid-dimensions`: {shape} section `{name}` must be positive and finite (currently {value})
    pub(crate) fn section_invalid_dimensions_shape_name_positive_finite(
        f0: impl Into<String>,
        f1: impl Into<String>,
        f2: impl Into<String>,
    ) -> Self {
        Self {
            kind: ErrorKind::SectionInvalidDimensionsShapeNamePositiveFinite { f0: f0.into(), f1: f1.into(), f2: f2.into() },
        }
    }

    /// `section/invalid-polygon`: polygon vertex ({x}, {y}) must have finite coordinates
    pub(crate) fn section_invalid_polygon(f0: impl Into<String>, f1: impl Into<String>) -> Self {
        Self { kind: ErrorKind::SectionInvalidPolygon { f0: f0.into(), f1: f1.into() } }
    }

    /// `section/invalid-second-moments`: section second moments must be finite (ix={ix}, iy={iy}, ixy={ixy})
    pub(crate) fn section_invalid_second_moments_finite_ixy_section_second(
        f0: impl Into<String>,
        f1: impl Into<String>,
        f2: impl Into<String>,
    ) -> Self {
        Self {
            kind: ErrorKind::SectionInvalidSecondMomentsFiniteIxySectionSecond { f0: f0.into(), f1: f1.into(), f2: f2.into() },
        }
    }

    /// `section/invalid-second-moments`: section second moments `ix` and `iy` must be positive (ix={ix}, iy={iy})
    pub(crate) fn section_invalid_second_moments_positive_section_second_moments(
        f0: impl Into<String>,
        f1: impl Into<String>,
    ) -> Self {
        Self { kind: ErrorKind::SectionInvalidSecondMomentsPositiveSectionSecondMoments { f0: f0.into(), f1: f1.into() } }
    }

    /// `section/invalid-second-moments`: section second moments are not positive semidefinite: ix*iy - ixy^2 = {} must be non-negative (ix={ix}, iy={iy}, ixy={ixy})
    pub(crate) fn section_invalid_second_moments_semidefinite_non_negative_positive(
        f0: impl Into<String>,
        f1: impl Into<String>,
        f2: impl Into<String>,
        f3: impl Into<String>,
    ) -> Self {
        Self {
            kind: ErrorKind::SectionInvalidSecondMomentsSemidefiniteNonNegativePositive {
                f0: f0.into(),
                f1: f1.into(),
                f2: f2.into(),
                f3: f3.into(),
            },
        }
    }

    /// `section/polygon-degenerate`: a polygon section needs at least 3 distinct vertices, got {}
    pub(crate) fn section_polygon_degenerate_needs_distinct_vertices_got(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::SectionPolygonDegenerateNeedsDistinctVerticesGot { f0: f0.into() } }
    }

    /// `section/polygon-degenerate`: polygon section area is too small to compute section properties (signed area {signed_area})
    pub(crate) fn section_polygon_degenerate_area_too_small_compute(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::SectionPolygonDegenerateAreaTooSmallCompute { f0: f0.into() } }
    }

    /// `section/polygon-self-intersecting`: polygon section edges intersect; the vertex list must form a simple closed polygon
    pub(crate) fn section_polygon_self_intersecting() -> Self {
        Self { kind: ErrorKind::SectionPolygonSelfIntersecting {} }
    }

    /// `section/polygon-too-few-vertices`: a polygon section needs at least 3 vertices, got {}
    pub(crate) fn section_polygon_too_few_vertices(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::SectionPolygonTooFewVertices { f0: f0.into() } }
    }

    /// `session/argument-invalid`: element `{id}` update needs at least one of the endpoint, load, temperature or convection values
    pub(crate) fn session_argument_invalid_update_needs_endpoint_convection(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::SessionArgumentInvalidUpdateNeedsEndpointConvection { f0: f0.into() } }
    }

    /// `session/argument-invalid`: element `{id}` cannot combine `clear_load` with a distributed load value
    pub(crate) fn session_argument_invalid_distributed_combine_clear_load(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::SessionArgumentInvalidDistributedCombineClearLoad { f0: f0.into() } }
    }

    /// `session/argument-invalid`: element `{id}` cannot combine `clear_temperature` with a temperature value
    pub(crate) fn session_argument_invalid_combine_clear_temperature_value(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::SessionArgumentInvalidCombineClearTemperatureValue { f0: f0.into() } }
    }

    /// `session/no-document`: this session has no open document; call create or open first
    pub(crate) fn session_no_document() -> Self {
        Self { kind: ErrorKind::SessionNoDocument {} }
    }

    /// `spectrum/invalid-combination`: unknown spectrum combination `{other}`; use `srss` or `cqc`
    pub(crate) fn spectrum_invalid_combination(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::SpectrumInvalidCombination { f0: f0.into() } }
    }

    /// `spectrum/invalid-damping`: the CQC combination requires a modal damping ratio
    pub(crate) fn spectrum_invalid_damping_combination_cqc_modal_damping() -> Self {
        Self { kind: ErrorKind::SpectrumInvalidDampingCombinationCqcModalDamping {} }
    }

    /// `spectrum/invalid-damping`: the CQC modal damping ratio must be finite and in (0, 1] (currently {value})
    pub(crate) fn spectrum_invalid_damping_finite_value_cqc_modal(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::SpectrumInvalidDampingFiniteValueCqcModal { f0: f0.into() } }
    }

    /// `stage/duplicate-name`: construction stage `{}` is defined more than once
    pub(crate) fn stage_duplicate_name(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::StageDuplicateName { f0: f0.into() } }
    }

    /// `stage/invalid-factor`: construction stage `{}` requires finite loads and gravity factors
    pub(crate) fn stage_invalid_factor(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::StageInvalidFactor { f0: f0.into() } }
    }

    /// `stage/invalid-name`: a construction stage requires a non-empty name
    pub(crate) fn stage_invalid_name() -> Self {
        Self { kind: ErrorKind::StageInvalidName {} }
    }

    /// `stage/no-elements`: construction stage `{}` activates no element; omit `elements` to keep every element
    pub(crate) fn stage_no_elements(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::StageNoElements { f0: f0.into() } }
    }

    /// `stage/none`: no construction stages are defined; add at least one stage before solving
    pub(crate) fn stage_none() -> Self {
        Self { kind: ErrorKind::StageNone {} }
    }

    /// `stage/unknown-element`: construction stage `{}` references unknown element `{id}`
    pub(crate) fn stage_unknown_element(f0: impl Into<String>, f1: impl Into<String>) -> Self {
        Self { kind: ErrorKind::StageUnknownElement { f0: f0.into(), f1: f1.into() } }
    }

    /// `support/invalid-direction`: inclined support direction of node `{node}` must be a finite non-zero vector (currently ({nx}, {ny}))
    pub(crate) fn support_invalid_direction_nx_ny_support_finite(
        f0: impl Into<String>,
        f1: impl Into<String>,
        f2: impl Into<String>,
    ) -> Self {
        Self { kind: ErrorKind::SupportInvalidDirectionNxNySupportFinite { f0: f0.into(), f1: f1.into(), f2: f2.into() } }
    }

    /// `support/invalid-direction`: node `{node}` already has a global constraint, prescribed displacement or spring; an inclined direction is a separate constraint frame
    pub(crate) fn support_invalid_direction_already_global_constraint_prescribed(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::SupportInvalidDirectionAlreadyGlobalConstraintPrescribed { f0: f0.into() } }
    }

    /// `support/invalid-direction`: inclined support direction of node `{}` must be a finite non-zero vector
    pub(crate) fn support_invalid_direction_support_finite_non_zero(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::SupportInvalidDirectionSupportFiniteNonZero { f0: f0.into() } }
    }

    /// `support/invalid-prescribed`: prescribed displacements must be finite
    pub(crate) fn support_invalid_prescribed() -> Self {
        Self { kind: ErrorKind::SupportInvalidPrescribed {} }
    }

    /// `support/invalid-spring`: spring stiffness of node `{node}` must be finite and non-negative
    pub(crate) fn support_invalid_spring_finite_non_negative_spring(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::SupportInvalidSpringFiniteNonNegativeSpring { f0: f0.into() } }
    }

    /// `support/invalid-spring`: spring stiffness of node `{node}` must be strictly positive
    pub(crate) fn support_invalid_spring_strictly_positive_spring_stiffness(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::SupportInvalidSpringStrictlyPositiveSpringStiffness { f0: f0.into() } }
    }

    /// `support/merge-conflict`: nodes `{}` and `{}` cannot be merged: {detail}
    pub(crate) fn support_merge_conflict(f0: impl Into<String>, f1: impl Into<String>, f2: impl Into<String>) -> Self {
        Self { kind: ErrorKind::SupportMergeConflict { f0: f0.into(), f1: f1.into(), f2: f2.into() } }
    }

    /// `support/no-freedom`: specify at least one of kx, ky, kz or kr; otherwise the spring carries no stiffness
    pub(crate) fn support_no_freedom_kx_ky_kz_kr() -> Self {
        Self { kind: ErrorKind::SupportNoFreedomKxKyKzKr {} }
    }

    /// `support/no-freedom`: specify at least one of ux, uy, uz or rz; otherwise no displacement is prescribed
    pub(crate) fn support_no_freedom_ux_uy_uz_displacement() -> Self {
        Self { kind: ErrorKind::SupportNoFreedomUxUyUzDisplacement {} }
    }

    /// `support/no-freedom`: specify at least one of dx, dy or dz; otherwise the support constrains no degree of freedom
    pub(crate) fn support_no_freedom_dx_dy_dz_support() -> Self {
        Self { kind: ErrorKind::SupportNoFreedomDxDyDzSupport {} }
    }

    /// `support/no-freedom`: specify at least one of dx, dy, dz or rz; otherwise the support constrains no degree of freedom
    pub(crate) fn support_no_freedom_dx_dy_dz_rz() -> Self {
        Self { kind: ErrorKind::SupportNoFreedomDxDyDzRz {} }
    }

    /// `support/no-freedom`: specify at least one of dx, dy, dz, rx, ry or rz; otherwise the support constrains no degree of freedom
    pub(crate) fn support_no_freedom_rx_ry_dx_dy() -> Self {
        Self { kind: ErrorKind::SupportNoFreedomRxRyDxDy {} }
    }

    /// `support/unknown-node`: support references unknown node `{node}`
    pub(crate) fn support_unknown_node_support_references_node(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::SupportUnknownNodeSupportReferencesNode { f0: f0.into() } }
    }

    /// `support/unknown-node`: support references unknown node `{}`
    pub(crate) fn support_unknown_node_reason2(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::SupportUnknownNodeReason2 { f0: f0.into() } }
    }

    /// `support/unknown-support`: node `{node}` has no support entry to remove
    pub(crate) fn support_unknown_support(f0: impl Into<String>) -> Self {
        Self { kind: ErrorKind::SupportUnknownSupport { f0: f0.into() } }
    }

    /// `element/invalid-load-span`: the N-API pair was incomplete.
    pub fn element_invalid_load_span_binding_pair() -> Self {
        Self { kind: ErrorKind::ElementInvalidLoadSpanBindingPair }
    }

    /// `session/argument-invalid`: a Node-API argument failed parsing.
    pub fn session_argument_invalid_reason(reason: impl Into<String>) -> Self {
        Self { kind: ErrorKind::SessionArgumentInvalidReason { reason: reason.into() } }
    }

    /// `document/serialize`: a Node-API response could not be serialized.
    pub fn document_serialize_napi_response(error: impl Into<String>) -> Self {
        Self { kind: ErrorKind::DocumentSerializeNapiResponse { error: error.into() } }
    }

    /// `combination/unknown-name`: the N-API removal found no such name.
    pub fn combination_unknown_name_napi(name: impl Into<String>) -> Self {
        Self { kind: ErrorKind::CombinationUnknownNameNapi { name: name.into() } }
    }

    /// Returns the stable error code.
    pub fn code(&self) -> &str {
        match &self.kind {
            ErrorKind::Protocol { code, .. } => code,
            ErrorKind::AbaqusLine { error, .. } | ErrorKind::WithElement { error, .. } => error.code(),
            ErrorKind::AnalysisDegenerateElement { .. } => "analysis/degenerate-element",
            ErrorKind::AnalysisInvalidAxisSpectrumResponseAxisAvailable { .. } => "analysis/invalid-axis",
            ErrorKind::AnalysisInvalidAxisFrequencyResponseAxisAvailable { .. } => "analysis/invalid-axis",
            ErrorKind::AnalysisInvalidDampingModalDampingRatioFinite { .. } => "analysis/invalid-damping",
            ErrorKind::AnalysisInvalidDampingSteadyStateDenominatorVanished { .. } => "analysis/invalid-damping",
            ErrorKind::AnalysisInvalidIncrements { .. } => "analysis/invalid-increments",
            ErrorKind::AnalysisInvalidIterations { .. } => "analysis/invalid-iterations",
            ErrorKind::AnalysisInvalidModesNumberModes { .. } => "analysis/invalid-modes",
            ErrorKind::AnalysisInvalidModesBucklingModeCount { .. } => "analysis/invalid-modes",
            ErrorKind::AnalysisInvalidOptionsAnalysisIterationTension { .. } => "analysis/invalid-options",
            ErrorKind::AnalysisInvalidOptionsToleranceFiniteNonNegative { .. } => "analysis/invalid-options",
            ErrorKind::AnalysisInvalidPointsFrequencySweepPoints { .. } => "analysis/invalid-points",
            ErrorKind::AnalysisInvalidPointsInfluenceLineSamplingRequested { .. } => "analysis/invalid-points",
            ErrorKind::AnalysisInvalidRangeNonNegativeStartFrequency { .. } => "analysis/invalid-range",
            ErrorKind::AnalysisInvalidRangeEndGreaterFrequencyFinite { .. } => "analysis/invalid-range",
            ErrorKind::AnalysisInvalidSpectrumResponsePointSpectrum { .. } => "analysis/invalid-spectrum",
            ErrorKind::AnalysisInvalidSpectrumPeriodNonNegativeFinite { .. } => "analysis/invalid-spectrum",
            ErrorKind::AnalysisInvalidSpectrumAccelerationFiniteSpectrum { .. } => "analysis/invalid-spectrum",
            ErrorKind::AnalysisInvalidStationsInternalForceSamplingStations { .. } => "analysis/invalid-stations",
            ErrorKind::AnalysisInvalidStationsStressRecoveryStationsRequested { .. } => "analysis/invalid-stations",
            ErrorKind::AnalysisInvalidStationsDeflectionSamplingStationsRequested { .. } => "analysis/invalid-stations",
            ErrorKind::AnalysisInvalidTolerance { .. } => "analysis/invalid-tolerance",
            ErrorKind::AnalysisNonFiniteDisplacement { .. } => "analysis/non-finite-displacement",
            ErrorKind::AnalysisNonFiniteResponse { .. } => "analysis/non-finite-response",
            ErrorKind::AnalysisNotConverged { .. } => "analysis/not-converged",
            ErrorKind::AnalysisSingularTangent { .. } => "analysis/singular-tangent",
            ErrorKind::AnalysisUnsupportedBoundary { .. } => "analysis/unsupported-boundary",
            ErrorKind::BucklingNonFinite { .. } => "buckling/non-finite",
            ErrorKind::CapabilityNotImplementedKindFormulationSpatialFrame { .. } => "capability/not-implemented",
            ErrorKind::CapabilityNotImplementedBuildModalSelfWeight { .. } => "capability/not-implemented",
            ErrorKind::CapabilityNotImplementedFrequencyResponseInclinedSupports { .. } => "capability/not-implemented",
            ErrorKind::CapabilityNotImplementedBucklingMemberBeam3dImplemented { .. } => "capability/not-implemented",
            ErrorKind::CapabilityNotImplementedStressRecoveryMemberBeam3d { .. } => "capability/not-implemented",
            ErrorKind::CapabilityNotImplementedDeflectionControlMemberBeam3d { .. } => "capability/not-implemented",
            ErrorKind::CapabilityNotImplementedSupportedGeometricNonlinearElements { .. } => "capability/not-implemented",
            ErrorKind::CapabilityNotImplementedGeometricNonlinearInclinedSupports { .. } => "capability/not-implemented",
            ErrorKind::CapabilityNotImplementedInsteadFeatureMembersLinear { .. } => "capability/not-implemented",
            ErrorKind::CapabilityNotImplementedDElementsDimensionBeam { .. } => "capability/not-implemented",
            ErrorKind::CapabilityNotImplementedSupportDirectionNodeAvailable { .. } => "capability/not-implemented",
            ErrorKind::CapabilityNotImplementedInfluenceLineModelsTwo { .. } => "capability/not-implemented",
            ErrorKind::CliInvalidOption { .. } => "cli/invalid-option",
            ErrorKind::CliInvalidUnits { .. } => "cli/invalid-units",
            ErrorKind::CliUnknownFormat { .. } => "cli/unknown-format",
            ErrorKind::CombinationDuplicatePattern { .. } => "combination/duplicate-pattern",
            ErrorKind::CombinationInvalidFactorNameLoadsGravityFactors { .. } => "combination/invalid-factor",
            ErrorKind::CombinationInvalidFactorPatternNameFactorLoad { .. } => "combination/invalid-factor",
            ErrorKind::CombinationInvalidFactorFactorsLoadCombinationFinite { .. } => "combination/invalid-factor",
            ErrorKind::CombinationInvalidFactorLoadsGravityThermalFactors { .. } => "combination/invalid-factor",
            ErrorKind::CombinationInvalidFactorThermalFactorLoadCombination { .. } => "combination/invalid-factor",
            ErrorKind::CombinationInvalidFactorPatternFactorLoadCombination { .. } => "combination/invalid-factor",
            ErrorKind::CombinationInvalidNameNonLoadCombinationEmpty { .. } => "combination/invalid-name",
            ErrorKind::CombinationInvalidNameReferencesPatternLoadCombination { .. } => "combination/invalid-name",
            ErrorKind::CombinationNoneBucklingLoadCombinationsDefined { .. } => "combination/none",
            ErrorKind::CombinationNoneLoadCombinationsDefinedAdd { .. } => "combination/none",
            ErrorKind::CombinationUnknownPattern { .. } => "combination/unknown-pattern",
            ErrorKind::CombinationUnknownNameNapi { .. } => "combination/unknown-name",
            ErrorKind::DocumentDimension { .. } => "document/dimension",
            ErrorKind::DocumentDimensionMismatchAddIdZSet { .. } => "document/dimension-mismatch",
            ErrorKind::DocumentDimensionMismatchMoveIdZSet { .. } => "document/dimension-mismatch",
            ErrorKind::DocumentDimensionMismatchUsesThereforeBeam3dId { .. } => "document/dimension-mismatch",
            ErrorKind::DocumentDimensionMismatchNonZeroGzSet { .. } => "document/dimension-mismatch",
            ErrorKind::DocumentDimensionMismatchLoadApplyZSet { .. } => "document/dimension-mismatch",
            ErrorKind::DocumentDimensionMismatchTranslationConstrainZSet { .. } => "document/dimension-mismatch",
            ErrorKind::DocumentDimensionMismatchRxRyConstrainRotation { .. } => "document/dimension-mismatch",
            ErrorKind::DocumentDimensionMismatchInclinedSupportDirectionDocuments { .. } => "document/dimension-mismatch",
            ErrorKind::DocumentDimensionMismatchKzSpringApplySet { .. } => "document/dimension-mismatch",
            ErrorKind::DocumentDimensionMismatchKrRotationalSpringsSpring { .. } => "document/dimension-mismatch",
            ErrorKind::DocumentDimensionMismatchDisplacementPrescribeZSet { .. } => "document/dimension-mismatch",
            ErrorKind::DocumentDimensionMismatchRzPrescribedRotationsPrescribe { .. } => "document/dimension-mismatch",
            ErrorKind::DocumentDimensionMismatchMxMyMomentApply { .. } => "document/dimension-mismatch",
            ErrorKind::DocumentDimensionMismatchBeam3dThreeDimensionalDocument { .. } => "document/dimension-mismatch",
            ErrorKind::DocumentInvalidGravity { .. } => "document/invalid-gravity",
            ErrorKind::DocumentParse { .. } => "document/parse",
            ErrorKind::DocumentSerializeLibrarySerializeError { .. } | ErrorKind::DocumentSerializeNapiResponse { .. } => {
                "document/serialize"
            }
            ErrorKind::DocumentSerializeDocumentSerializeError { .. } => "document/serialize",
            ErrorKind::DocumentSerializeResultSerializeError { .. } => "document/serialize",
            ErrorKind::DocumentSerializeHeatResultSerializeError { .. } => "document/serialize",
            ErrorKind::DocumentSerializeModalResultSerializeError { .. } => "document/serialize",
            ErrorKind::DocumentSerializeBucklingResultSerializeError { .. } => "document/serialize",
            ErrorKind::DocumentSerializeBucklingCombinationResultSerialize { .. } => "document/serialize",
            ErrorKind::DocumentSerializeInternalForceResultSerialize { .. } => "document/serialize",
            ErrorKind::DocumentSerializeReactionSummarySerializeError { .. } => "document/serialize",
            ErrorKind::DocumentSerializeStressResultSerializeError { .. } => "document/serialize",
            ErrorKind::DocumentSerializeDeflectionResultSerializeError { .. } => "document/serialize",
            ErrorKind::DocumentSerializeInfluenceLineResultSerialize { .. } => "document/serialize",
            ErrorKind::DocumentSerializeTrainInfluenceLineResult { .. } => "document/serialize",
            ErrorKind::DocumentSerializeNodalStressResultSerialize { .. } => "document/serialize",
            ErrorKind::DocumentSerializeLoadCaseSummarySerialize { .. } => "document/serialize",
            ErrorKind::DocumentSerializeModelSummarySerializeError { .. } => "document/serialize",
            ErrorKind::DocumentSerializeCombinationResultSerializeError { .. } => "document/serialize",
            ErrorKind::DocumentSerializeEnvelopeReportSerializeError { .. } => "document/serialize",
            ErrorKind::DocumentSerializeSpectrumResponseResultSerialize { .. } => "document/serialize",
            ErrorKind::DocumentSerializeFrequencyResponseResultSerialize { .. } => "document/serialize",
            ErrorKind::DocumentSerializeConstructionStageResultSerialize { .. } => "document/serialize",
            ErrorKind::DocumentSerializeNonlinearResultSerializeError { .. } => "document/serialize",
            ErrorKind::DocumentSerializeTensionResultSerializeError { .. } => "document/serialize",
            ErrorKind::DocumentSerializeMatrixReportSerializeError { .. } => "document/serialize",
            ErrorKind::ElementDegenerateIdIdenticalStartEnd { .. } => "element/degenerate",
            ErrorKind::ElementDegenerateNeedsReconnectId { .. } => "element/degenerate",
            ErrorKind::ElementDegenerateMergingWouldCollapseZero { .. } => "element/degenerate",
            ErrorKind::ElementDegenerateIdenticalStartEndNodes { .. } => "element/degenerate",
            ErrorKind::ElementDistributedLoadRequiresBeamInsteadIdCarryW { .. } => "element/distributed-load-requires-beam",
            ErrorKind::ElementDistributedLoadRequiresBeamSpanIdCarryTruss { .. } => "element/distributed-load-requires-beam",
            ErrorKind::ElementDistributedLoadRequiresBeamAppliedElementsWBeam { .. } => {
                "element/distributed-load-requires-beam"
            }
            ErrorKind::ElementDuplicateId { .. } => "element/duplicate-id",
            ErrorKind::ElementGradientRequiresBeamIdTrussCarryGradient { .. } => "element/gradient-requires-beam",
            ErrorKind::ElementGradientRequiresBeamGradientsImplementedTwoDimensional { .. } => "element/gradient-requires-beam",
            ErrorKind::ElementInactiveDof { .. } => "element/inactive-dof",
            ErrorKind::ElementInvalidDistributedLoadWIdDistributedLoad { .. } => "element/invalid-distributed-load",
            ErrorKind::ElementInvalidDistributedLoadNameIdDistributedLoad { .. } => "element/invalid-distributed-load",
            ErrorKind::ElementInvalidDistributedLoadWDistributedLoadFinite { .. } => "element/invalid-distributed-load",
            ErrorKind::ElementInvalidDistributedLoadNameDistributedLoadFinite { .. } => "element/invalid-distributed-load",
            ErrorKind::ElementInvalidFractionSplitFractionStrictlyBetween { .. } => "element/invalid-fraction",
            ErrorKind::ElementInvalidFractionSplittingProduceCoordinatesId { .. } => "element/invalid-fraction",
            ErrorKind::ElementInvalidInertiaValueBeamIdInertia { .. } => "element/invalid-inertia",
            ErrorKind::ElementInvalidInertiaExplicitBeamMaterialSection { .. } => "element/invalid-inertia",
            ErrorKind::ElementInvalidInertiaValueBeam3dIdInertia { .. } => "element/invalid-inertia",
            ErrorKind::ElementInvalidInertiaExplicitMaterialSectionProvides { .. } => "element/invalid-inertia",
            ErrorKind::ElementInvalidInertiaInertiaweakBeam3dIdFinite { .. } => "element/invalid-inertia",
            ErrorKind::ElementInvalidInertiaBeamFiniteInertiaPositive { .. } => "element/invalid-inertia",
            ErrorKind::ElementInvalidInertiaBeamMaterialSectionProvides { .. } => "element/invalid-inertia",
            ErrorKind::ElementInvalidInertiaMaterialSectionProvidesBeam3d { .. } => "element/invalid-inertia",
            ErrorKind::ElementInvalidInertiaInertiaweakBeam3dFinitePositive { .. } => "element/invalid-inertia",
            ErrorKind::ElementInvalidLoadSpanNeedsNeitherIdBoth { .. } => "element/invalid-load-span",
            ErrorKind::ElementInvalidLoadSpanIdSatisfySpanStart { .. } => "element/invalid-load-span",
            ErrorKind::ElementInvalidLoadSpanSatisfySpanStartEnd { .. } => "element/invalid-load-span",
            ErrorKind::ElementInvalidLoadSpanDeclareFractionBothDistributed { .. }
            | ErrorKind::ElementInvalidLoadSpanBindingPair => "element/invalid-load-span",
            ErrorKind::ElementInvalidOrientationIdFiniteVectorOrientation { .. } => "element/invalid-orientation",
            ErrorKind::ElementInvalidOrientationZeroIdVectorOrientation { .. } => "element/invalid-orientation",
            ErrorKind::ElementInvalidOrientationParallelMemberAxisId { .. } => "element/invalid-orientation",
            ErrorKind::ElementInvalidOrientationAngleIdFiniteOrientation { .. } => "element/invalid-orientation",
            ErrorKind::ElementInvalidOrientationFiniteVectorOrientation { .. } => "element/invalid-orientation",
            ErrorKind::ElementInvalidOrientationZeroVectorOrientation { .. } => "element/invalid-orientation",
            ErrorKind::ElementInvalidOrientationParallelMemberAxisVector { .. } => "element/invalid-orientation",
            ErrorKind::ElementInvalidOrientationAngleFiniteOrientation { .. } => "element/invalid-orientation",
            ErrorKind::ElementInvalidRelease { .. } => "element/invalid-release",
            ErrorKind::ElementInvalidTemperature { .. } => "element/invalid-temperature",
            ErrorKind::ElementInvalidTemperatureGradientIdTemperatureGradientFinite { .. } => {
                "element/invalid-temperature-gradient"
            }
            ErrorKind::ElementInvalidTemperatureGradientTemperatureGradientFinite { .. } => {
                "element/invalid-temperature-gradient"
            }
            ErrorKind::ElementInvalidTorsionValueIdFiniteBeam3d { .. } => "element/invalid-torsion",
            ErrorKind::ElementInvalidTorsionExplicitIdMaterialSection { .. } => "element/invalid-torsion",
            ErrorKind::ElementInvalidTorsionFiniteMaterialSectionProvides { .. } => "element/invalid-torsion",
            ErrorKind::ElementMissingDistributedLoad { .. } => "element/missing-distributed-load",
            ErrorKind::ElementReleaseRequiresBeam { .. } => "element/release-requires-beam",
            ErrorKind::ElementSplitUnsupportedLoadPartialSpanDistributedLoad { .. } => "element/split-unsupported-load",
            ErrorKind::ElementSplitUnsupportedLoadLinearlyVaryingDistributedLoad { .. } => "element/split-unsupported-load",
            ErrorKind::ElementSplitUnsupportedLoadThroughDepthTemperatureGradient { .. } => "element/split-unsupported-load",
            ErrorKind::ElementTensionOnlyRequiresTruss { .. } => "element/tension-only-requires-truss",
            ErrorKind::ElementUnknownIdId { .. } => "element/unknown-id",
            ErrorKind::ElementUnknownIdTrack { .. } => "element/unknown-id",
            ErrorKind::ElementUnknownIdReason3 { .. } => "element/unknown-id",
            ErrorKind::ElementUnknownIdEvaluated { .. } => "element/unknown-id",
            ErrorKind::ElementUnknownNodeIdReferencesNode { .. } => "element/unknown-node",
            ErrorKind::ElementUnknownNodeReason2 { .. } => "element/unknown-node",
            ErrorKind::ElementUnknownNodeReason3 { .. } => "element/unknown-node",
            ErrorKind::ElementUnknownNodeReferencesNode { .. } => "element/unknown-node",
            ErrorKind::ElementUnknownNodeReason5 { .. } => "element/unknown-node",
            ErrorKind::ElementZeroLengthMovingNodeWouldCollapse { .. } => "element/zero-length",
            ErrorKind::ElementZeroLengthIdZeroLength { .. } => "element/zero-length",
            ErrorKind::ElementZeroLengthSplittingSegmentWouldCollapse { .. } => "element/zero-length",
            ErrorKind::ElementZeroLengthZeroLength { .. } => "element/zero-length",
            ErrorKind::ExportInvalidContourUnsupportedQuantityOtherValid { .. } => "export/invalid-contour",
            ErrorKind::ExportInvalidContourOptionAppliesSvgPdf { .. } => "export/invalid-contour",
            ErrorKind::ExportInvalidDrawingUnsupportedKindOtherValid { .. } => "export/invalid-drawing",
            ErrorKind::ExportInvalidDrawingOptionAppliesPdfSvg { .. } => "export/invalid-drawing",
            ErrorKind::ExportInvalidDrawingContourOptionsCombinedSvg { .. } => "export/invalid-drawing",
            ErrorKind::ExportInvalidModelCoordinatesFiniteDrawnSvg { .. } => "export/invalid-model",
            ErrorKind::ExportInvalidModelModeShapesCarryEntry { .. } => "export/invalid-model",
            ErrorKind::ExportInvalidModelExportFindSvgNode { .. } => "export/invalid-model",
            ErrorKind::ExportInvalidModelVtkExportFindNode { .. } => "export/invalid-model",
            ErrorKind::ExportInvalidScale { .. } => "export/invalid-scale",
            ErrorKind::ExportMismatchNodesSolutionMatchModel { .. } => "export/mismatch",
            ErrorKind::ExportMismatchCountSolutionMatchModel { .. } => "export/mismatch",
            ErrorKind::ExportNoBeamDiagramForceModelMembersDiagram { .. } => "export/no-beam-diagram",
            ErrorKind::ExportNoBeamDiagramModelMembersDiagramDraw { .. } => "export/no-beam-diagram",
            ErrorKind::ExportNoEnvelope { .. } => "export/no-envelope",
            ErrorKind::ExportNoModes { .. } => "export/no-modes",
            ErrorKind::ExportNoReactions { .. } => "export/no-reactions",
            ErrorKind::ExportNoSolutionDisplacementDrawModelNodes { .. } => "export/no-solution",
            ErrorKind::ExportNoSolutionReactionDrawModelNodes { .. } => "export/no-solution",
            ErrorKind::ExportNoSolutionOverlayShapeModelNodes { .. } => "export/no-solution",
            ErrorKind::ExportNoSolutionModeShapeDrawModel { .. } => "export/no-solution",
            ErrorKind::ExportNoSolutionSummaryDrawModelNodes { .. } => "export/no-solution",
            ErrorKind::ExportNoSolutionShapeDrawModelNodes { .. } => "export/no-solution",
            ErrorKind::FileExists { .. } => "file/exists",
            ErrorKind::HeatInvalidAmbientAmbientTemperatureFinite { .. } => "heat/invalid-ambient",
            ErrorKind::HeatInvalidAmbientReason2 { .. } => "heat/invalid-ambient",
            ErrorKind::HeatInvalidConvectionIdConvectionCoefficientPositive { .. } => "heat/invalid-convection",
            ErrorKind::HeatInvalidConvectionReason2 { .. } => "heat/invalid-convection",
            ErrorKind::HeatInvalidConvectionConvectionCoefficientPositiveFinite { .. } => "heat/invalid-convection",
            ErrorKind::HeatInvalidPerimeterIdPerimeterPositiveFinite { .. } => "heat/invalid-perimeter",
            ErrorKind::HeatInvalidPerimeterReason2 { .. } => "heat/invalid-perimeter",
            ErrorKind::HeatInvalidPerimeterPerimeterPositiveFinite { .. } => "heat/invalid-perimeter",
            ErrorKind::HeatMissingAmbient { .. } => "heat/missing-ambient",
            ErrorKind::HeatMissingPerimeter { .. } => "heat/missing-perimeter",
            ErrorKind::HeatNoFixedTemperatureSteadyStateNodeHeat { .. } => "heat/no-fixed-temperature",
            ErrorKind::HeatNoFixedTemperatureMatrixSingularEveryConnected { .. } => "heat/no-fixed-temperature",
            ErrorKind::HeatNoFixedTemperatureSolutionFiniteCheckTemperatures { .. } => "heat/no-fixed-temperature",
            ErrorKind::ImportAbaqusDuplicateElement { .. } => "import/abaqus-duplicate-element",
            ErrorKind::ImportAbaqusDuplicateNode { .. } => "import/abaqus-duplicate-node",
            ErrorKind::ImportAbaqusElementWithoutSection { .. } => "import/abaqus-element-without-section",
            ErrorKind::ImportAbaqusMalformedLine { .. } => "import/abaqus-malformed-line",
            ErrorKind::ImportAbaqusNoNodes { .. } => "import/abaqus-no-nodes",
            ErrorKind::ImportAbaqusUnknownElement { .. } => "import/abaqus-unknown-element",
            ErrorKind::ImportAbaqusUnknownMaterial { .. } => "import/abaqus-unknown-material",
            ErrorKind::ImportAbaqusUnknownNodeIdReferencesLineNode { .. } => "import/abaqus-unknown-node",
            ErrorKind::ImportAbaqusUnknownNodeKeywordReferencesSetTarget { .. } => "import/abaqus-unknown-node",
            ErrorKind::ImportAbaqusUnknownNodeContainsSetTargetId { .. } => "import/abaqus-unknown-node",
            ErrorKind::ImportAbaqusUnsupportedBeamBeamRepresentedThreeDimensional { .. } => "import/abaqus-unsupported-beam",
            ErrorKind::ImportAbaqusUnsupportedBeamBeam3dMembersProducedAbaqus { .. } => "import/abaqus-unsupported-beam",
            ErrorKind::ImportAbaqusUnsupportedBeamSection { .. } => "import/abaqus-unsupported-beam-section",
            ErrorKind::ImportAbaqusUnsupportedElementType { .. } => "import/abaqus-unsupported-element-type",
            ErrorKind::ImportAbaqusUnsupportedInclude { .. } => "import/abaqus-unsupported-include",
            ErrorKind::InfluenceEmptyTrain { .. } => "influence/empty-train",
            ErrorKind::InfluenceInvalidAxleLoad { .. } => "influence/invalid-axle-load",
            ErrorKind::InfluenceInvalidComponent { .. } => "influence/invalid-component",
            ErrorKind::InfluenceInvalidPosition { .. } => "influence/invalid-position",
            ErrorKind::InfluenceInvalidStep { .. } => "influence/invalid-step",
            ErrorKind::InfluenceLoadsPresent { .. } => "influence/loads-present",
            ErrorKind::InfluenceNegativeSpacing { .. } => "influence/negative-spacing",
            ErrorKind::InfluenceSpacingMismatch { .. } => "influence/spacing-mismatch",
            ErrorKind::InfluenceTrackNotBeam { .. } => "influence/track-not-beam",
            ErrorKind::IoRead { .. } => "io/read",
            ErrorKind::IoWriteCreateDirectoryError { .. } => "io/write",
            ErrorKind::IoWriteWriteError { .. } => "io/write",
            ErrorKind::IoWriteExportCreateDirectoryError { .. } => "io/write",
            ErrorKind::LoadInvalidHeatIdHeatFlowNode { .. } => "load/invalid-heat",
            ErrorKind::LoadInvalidHeatHeatFlowNodeFinite { .. } => "load/invalid-heat",
            ErrorKind::LoadUnknownLoadPatternLoadEntryNode { .. } => "load/unknown-load",
            ErrorKind::LoadUnknownLoadRemoveNodeLoadEntry { .. } => "load/unknown-load",
            ErrorKind::LoadUnknownNode { .. } => "load/unknown-node",
            ErrorKind::MaterialInvalidMaterialEPositive { .. } => "material/invalid",
            ErrorKind::MaterialInvalidCrossSectionalAreaFinite { .. } => "material/invalid",
            ErrorKind::MaterialInvalidEffectiveAreaFinitePositive { .. } => "material/invalid",
            ErrorKind::MaterialInvalidEValueFinitePositive { .. } => "material/invalid",
            ErrorKind::MaterialInvalidValueFinitePositive { .. } => "material/invalid",
            ErrorKind::MaterialInvalidAllowableStress { .. } => "material/invalid-allowable-stress",
            ErrorKind::MaterialInvalidAlpha { .. } => "material/invalid-alpha",
            ErrorKind::MaterialInvalidConductivityThermalConductivityPositiveFinite { .. } => "material/invalid-conductivity",
            ErrorKind::MaterialInvalidConductivityHeatConductionAnalysisOther { .. } => "material/invalid-conductivity",
            ErrorKind::MaterialInvalidDensityMaterialFiniteNonNegative { .. } => "material/invalid-density",
            ErrorKind::MaterialInvalidDensityModalAnalysisNodalPositive { .. } => "material/invalid-density",
            ErrorKind::MaterialInvalidDensityModelSummaryFiniteNon { .. } => "material/invalid-density",
            ErrorKind::MaterialInvalidDensityGravityPositiveMassDensity { .. } => "material/invalid-density",
            ErrorKind::MaterialInvalidPoisson { .. } => "material/invalid-poisson",
            ErrorKind::MaterialInvalidSectionIDepthHalfFlange { .. } => "material/invalid-section",
            ErrorKind::MaterialInvalidSectionIWebWidthFlange { .. } => "material/invalid-section",
            ErrorKind::MaterialInvalidSectionBoxWallHeightHalf { .. } => "material/invalid-section",
            ErrorKind::MaterialInvalidSectionTubeOuterDiameterGreater { .. } => "material/invalid-section",
            ErrorKind::MaterialInvalidSectionChannelDepthHalfFlange { .. } => "material/invalid-section",
            ErrorKind::MaterialInvalidSectionChannelWebWidthFlange { .. } => "material/invalid-section",
            ErrorKind::MaterialInvalidSectionShapeNamePositiveFinite { .. } => "material/invalid-section",
            ErrorKind::MaterialInvalidShearMaterialValueShearModulus { .. } => "material/invalid-shear",
            ErrorKind::MaterialInvalidShearDerivedSupplyExplicitShear { .. } => "material/invalid-shear",
            ErrorKind::MaterialMissingAlphaChangeDeclaresTemperatureMaterial { .. } => "material/missing-alpha",
            ErrorKind::MaterialMissingAlphaGradientDeclaresTemperatureMaterial { .. } => "material/missing-alpha",
            ErrorKind::MaterialMissingSectionElementsProvideExtremeFibre { .. } => "material/missing-section",
            ErrorKind::MaterialMissingSectionNeedsBeamParametricStress { .. } => "material/missing-section",
            ErrorKind::MaterialMissingSectionDeclaresTemperatureGradientDefine { .. } => "material/missing-section",
            ErrorKind::MaterialUnknownPreset { .. } => "material/unknown-preset",
            ErrorKind::ModalNoModes { .. } => "modal/no-modes",
            ErrorKind::ModalZeroMassRowDegreeFreedomDof { .. } => "modal/zero-mass",
            ErrorKind::ModalZeroMassColumnDegreeFreedomDof { .. } => "modal/zero-mass",
            ErrorKind::ModelMechanismPivotNearZeroStiffness { .. } => "model/mechanism",
            ErrorKind::ModelMechanismSolutionNonFiniteValues { .. } => "model/mechanism",
            ErrorKind::ModelMechanismModalDegreesFreedomAvailable { .. } => "model/mechanism",
            ErrorKind::ModelMechanismUnconstrainedBucklingDegreesFreedom { .. } => "model/mechanism",
            ErrorKind::ModelMechanismPositiveDefiniteProceedStiffness { .. } => "model/mechanism",
            ErrorKind::ModelMechanismNonlinearDegreesFreedomAvailable { .. } => "model/mechanism",
            ErrorKind::ModelNoElements { .. } => "model/no-elements",
            ErrorKind::ModelNoNodes { .. } => "model/no-nodes",
            ErrorKind::NodeDuplicateId { .. } => "node/duplicate-id",
            ErrorKind::NodeInvalidCoordinateNeedsMoveIdX { .. } => "node/invalid-coordinate",
            ErrorKind::NodeInvalidCoordinateCoordinatesIdFiniteX { .. } => "node/invalid-coordinate",
            ErrorKind::NodeInvalidCoordinateSummaryProducedFiniteCoordinates { .. } => "node/invalid-coordinate",
            ErrorKind::NodeInvalidMassIdMassNodeFinite { .. } => "node/invalid-mass",
            ErrorKind::NodeInvalidMassMassNodeFiniteNon { .. } => "node/invalid-mass",
            ErrorKind::NodeInvalidTemperatureIdFixedTemperatureNode { .. } => "node/invalid-temperature",
            ErrorKind::NodeInvalidTemperatureFixedTemperatureNodeFinite { .. } => "node/invalid-temperature",
            ErrorKind::NodeMergeInvalid { .. } => "node/merge-invalid",
            ErrorKind::NodeReferencedByElement { .. } => "node/referenced-by-element",
            ErrorKind::NodeReferencedByLoad { .. } => "node/referenced-by-load",
            ErrorKind::NodeReferencedBySupport { .. } => "node/referenced-by-support",
            ErrorKind::NodeUnknownIdIdNode { .. } => "node/unknown-id",
            ErrorKind::NodeUnknownIdNode { .. } => "node/unknown-id",
            ErrorKind::NodeUnknownIdReason3 { .. } => "node/unknown-id",
            ErrorKind::NodeUnknownIdReason4 { .. } => "node/unknown-id",
            ErrorKind::PatternInvalidName { .. } => "pattern/invalid-name",
            ErrorKind::PatternUnknownPattern { .. } => "pattern/unknown-pattern",
            ErrorKind::ResultNoReaction { .. } => "result/no-reaction",
            ErrorKind::ResultUnknownElement { .. } => "result/unknown-element",
            ErrorKind::ResultUnknownNode { .. } => "result/unknown-node",
            ErrorKind::SectionInvalidDimensionsITfHalfFlange { .. } => "section/invalid-dimensions",
            ErrorKind::SectionInvalidDimensionsIWebTwB { .. } => "section/invalid-dimensions",
            ErrorKind::SectionInvalidDimensionsRectangularTubeWallHalf { .. } => "section/invalid-dimensions",
            ErrorKind::SectionInvalidDimensionsChannelTfHalfFlange { .. } => "section/invalid-dimensions",
            ErrorKind::SectionInvalidDimensionsChannelWebTwB { .. } => "section/invalid-dimensions",
            ErrorKind::SectionInvalidDimensionsAngleWHeightWidth { .. } => "section/invalid-dimensions",
            ErrorKind::SectionInvalidDimensionsTfTFlangeHeight { .. } => "section/invalid-dimensions",
            ErrorKind::SectionInvalidDimensionsWebTwBT { .. } => "section/invalid-dimensions",
            ErrorKind::SectionInvalidDimensionsZWWidthT { .. } => "section/invalid-dimensions",
            ErrorKind::SectionInvalidDimensionsZHalfHeightT { .. } => "section/invalid-dimensions",
            ErrorKind::SectionInvalidDimensionsShapeNamePositiveFinite { .. } => "section/invalid-dimensions",
            ErrorKind::SectionInvalidPolygon { .. } => "section/invalid-polygon",
            ErrorKind::SectionInvalidSecondMomentsFiniteIxySectionSecond { .. } => "section/invalid-second-moments",
            ErrorKind::SectionInvalidSecondMomentsPositiveSectionSecondMoments { .. } => "section/invalid-second-moments",
            ErrorKind::SectionInvalidSecondMomentsSemidefiniteNonNegativePositive { .. } => "section/invalid-second-moments",
            ErrorKind::SectionPolygonDegenerateNeedsDistinctVerticesGot { .. } => "section/polygon-degenerate",
            ErrorKind::SectionPolygonDegenerateAreaTooSmallCompute { .. } => "section/polygon-degenerate",
            ErrorKind::SectionPolygonSelfIntersecting { .. } => "section/polygon-self-intersecting",
            ErrorKind::SectionPolygonTooFewVertices { .. } => "section/polygon-too-few-vertices",
            ErrorKind::SessionArgumentInvalidUpdateNeedsEndpointConvection { .. }
            | ErrorKind::SessionArgumentInvalidReason { .. } => "session/argument-invalid",
            ErrorKind::SessionArgumentInvalidDistributedCombineClearLoad { .. } => "session/argument-invalid",
            ErrorKind::SessionArgumentInvalidCombineClearTemperatureValue { .. } => "session/argument-invalid",
            ErrorKind::SessionNoDocument { .. } => "session/no-document",
            ErrorKind::SpectrumInvalidCombination { .. } => "spectrum/invalid-combination",
            ErrorKind::SpectrumInvalidDampingCombinationCqcModalDamping { .. } => "spectrum/invalid-damping",
            ErrorKind::SpectrumInvalidDampingFiniteValueCqcModal { .. } => "spectrum/invalid-damping",
            ErrorKind::StageDuplicateName { .. } => "stage/duplicate-name",
            ErrorKind::StageInvalidFactor { .. } => "stage/invalid-factor",
            ErrorKind::StageInvalidName { .. } => "stage/invalid-name",
            ErrorKind::StageNoElements { .. } => "stage/no-elements",
            ErrorKind::StageNone { .. } => "stage/none",
            ErrorKind::StageUnknownElement { .. } => "stage/unknown-element",
            ErrorKind::SupportInvalidDirectionNxNySupportFinite { .. } => "support/invalid-direction",
            ErrorKind::SupportInvalidDirectionAlreadyGlobalConstraintPrescribed { .. } => "support/invalid-direction",
            ErrorKind::SupportInvalidDirectionSupportFiniteNonZero { .. } => "support/invalid-direction",
            ErrorKind::SupportInvalidPrescribed { .. } => "support/invalid-prescribed",
            ErrorKind::SupportInvalidSpringFiniteNonNegativeSpring { .. } => "support/invalid-spring",
            ErrorKind::SupportInvalidSpringStrictlyPositiveSpringStiffness { .. } => "support/invalid-spring",
            ErrorKind::SupportMergeConflict { .. } => "support/merge-conflict",
            ErrorKind::SupportNoFreedomKxKyKzKr { .. } => "support/no-freedom",
            ErrorKind::SupportNoFreedomUxUyUzDisplacement { .. } => "support/no-freedom",
            ErrorKind::SupportNoFreedomDxDyDzSupport { .. } => "support/no-freedom",
            ErrorKind::SupportNoFreedomDxDyDzRz { .. } => "support/no-freedom",
            ErrorKind::SupportNoFreedomRxRyDxDy { .. } => "support/no-freedom",
            ErrorKind::SupportUnknownNodeSupportReferencesNode { .. } => "support/unknown-node",
            ErrorKind::SupportUnknownNodeReason2 { .. } => "support/unknown-node",
            ErrorKind::SupportUnknownSupport { .. } => "support/unknown-support",
        }
    }

    /// Returns the human-readable message derived from this failure value.
    pub fn message(&self) -> String {
        match &self.kind {
            ErrorKind::Protocol { message, .. } => message.clone(),
            ErrorKind::AbaqusLine { line, error } => format!("line {}: {}", line, error.message()),
            ErrorKind::WithElement { element, error } => format!("{} (element `{}`)", error.message(), element),
            ErrorKind::AnalysisDegenerateElement { f0, f1 } => format!("the bar between nodes `{f0}` and `{f1}` collapses to zero length during the nonlinear iteration"),
            ErrorKind::AnalysisInvalidAxisSpectrumResponseAxisAvailable { f0, f1 } => format!("response-spectrum axis {f0} is not available in a {f1}-dimensional model; use axis 0 or 1"),
            ErrorKind::AnalysisInvalidAxisFrequencyResponseAxisAvailable { f0, f1 } => format!("frequency-response axis {f0} is not available in a {f1}-dimensional model; use axis 0 or 1"),
            ErrorKind::AnalysisInvalidDampingModalDampingRatioFinite { f0 } => format!("the modal damping ratio must be finite and positive (currently {f0})"),
            ErrorKind::AnalysisInvalidDampingSteadyStateDenominatorVanished { f0 } => format!("the steady-state denominator vanished at {f0} Hz"),
            ErrorKind::AnalysisInvalidIncrements { .. } => "the nonlinear load increments must be at least 1".to_owned(),
            ErrorKind::AnalysisInvalidIterations { .. } => "the nonlinear iteration limit must be at least 1".to_owned(),
            ErrorKind::AnalysisInvalidModesNumberModes { .. } => "the number of modes must be at least 1".to_owned(),
            ErrorKind::AnalysisInvalidModesBucklingModeCount { .. } => "buckling mode count must be at least 1".to_owned(),
            ErrorKind::AnalysisInvalidOptionsAnalysisIterationTension { .. } => "tension-only analysis requires at least one iteration".to_owned(),
            ErrorKind::AnalysisInvalidOptionsToleranceFiniteNonNegative { f0 } => format!("tension-only tolerance must be finite and non-negative (currently {f0})"),
            ErrorKind::AnalysisInvalidPointsFrequencySweepPoints { f0 } => format!("the frequency sweep requires at least 2 points (currently {f0})"),
            ErrorKind::AnalysisInvalidPointsInfluenceLineSamplingRequested { f0 } => format!("influence line sampling requires at least 2 points, but {f0} were requested"),
            ErrorKind::AnalysisInvalidRangeNonNegativeStartFrequency { f0 } => format!("the start frequency must be finite and non-negative (currently {f0})"),
            ErrorKind::AnalysisInvalidRangeEndGreaterFrequencyFinite { f0, f1 } => format!("the end frequency must be finite and greater than the start frequency (currently {f0}..{f1})"),
            ErrorKind::AnalysisInvalidSpectrumResponsePointSpectrum { .. } => "the response spectrum requires at least one point".to_owned(),
            ErrorKind::AnalysisInvalidSpectrumPeriodNonNegativeFinite { f0 } => format!("spectrum period must be finite and non-negative (currently {f0})"),
            ErrorKind::AnalysisInvalidSpectrumAccelerationFiniteSpectrum { f0 } => format!("spectrum acceleration must be finite (currently {f0})"),
            ErrorKind::AnalysisInvalidStationsInternalForceSamplingStations { f0 } => format!("internal force sampling requires at least 2 stations, but {f0} were requested"),
            ErrorKind::AnalysisInvalidStationsStressRecoveryStationsRequested { f0 } => format!("stress recovery requires at least 2 stations, but {f0} were requested"),
            ErrorKind::AnalysisInvalidStationsDeflectionSamplingStationsRequested { f0 } => format!("deflection sampling requires at least 2 stations, but {f0} were requested"),
            ErrorKind::AnalysisInvalidTolerance { f0 } => format!("the nonlinear convergence tolerance must be finite and positive (currently {f0})"),
            ErrorKind::AnalysisNonFiniteDisplacement { f0, f1 } => format!("the nonlinear iteration produced non-finite displacements at load step {f0}/{f1}"),
            ErrorKind::AnalysisNonFiniteResponse { f0, f1 } => format!("the steady-state amplitude of node `{f0}` is not finite at {f1} Hz"),
            ErrorKind::AnalysisNotConverged { f0, f1, f2, f3, f4 } => format!("geometric nonlinear analysis did not converge after {f0} iterations at load step {f1}/{f2} (residual {f3}, tolerance {f4})"),
            ErrorKind::AnalysisSingularTangent { f0, f1 } => format!("the nonlinear tangent is singular at load step {f0}/{f1}; the configuration is unstable"),
            ErrorKind::AnalysisUnsupportedBoundary { .. } => "frequency-response analysis requires homogeneous supports; non-zero prescribed displacements are not supported".to_owned(),
            ErrorKind::BucklingNonFinite { f0 } => format!("the axial force of element `{f0}` is not finite"),
            ErrorKind::CapabilityNotImplementedKindFormulationSpatialFrame { f0 } => format!("kind `beam` is the two-dimensional beam formulation; use `beam3d` for spatial frame members in a dimension=3 document (element `{f0}`)"),
            ErrorKind::CapabilityNotImplementedBuildModalSelfWeight { f0 } => format!("{f0} is not implemented; this build supports 2D truss/beam, 3D truss, linear static, modal, self-weight and linear buckling analysis (truss2d/beam2d/truss3d/modal/buckling)"),
            ErrorKind::CapabilityNotImplementedFrequencyResponseInclinedSupports { .. } => "frequency-response analysis with inclined supports is not implemented".to_owned(),
            ErrorKind::CapabilityNotImplementedBucklingMemberBeam3dImplemented { f0 } => format!("buckling is not implemented for beam3d member `{f0}`"),
            ErrorKind::CapabilityNotImplementedStressRecoveryMemberBeam3d { f0 } => format!("stress recovery is not implemented for beam3d member `{f0}`"),
            ErrorKind::CapabilityNotImplementedDeflectionControlMemberBeam3d { f0 } => format!("deflection control is not implemented for beam3d member `{f0}`"),
            ErrorKind::CapabilityNotImplementedSupportedGeometricNonlinearElements { .. } => "geometric nonlinear analysis of beam elements is not implemented; only truss models are supported".to_owned(),
            ErrorKind::CapabilityNotImplementedGeometricNonlinearInclinedSupports { .. } => "geometric nonlinear analysis with inclined supports is not implemented".to_owned(),
            ErrorKind::CapabilityNotImplementedInsteadFeatureMembersLinear { f0 } => format!("{f0} is not implemented for beam3d members; use linear static analysis instead"),
            ErrorKind::CapabilityNotImplementedDElementsDimensionBeam { f0 } => format!("3D beam elements (element `{f0}`) are not implemented; beam supports dimension=2 only"),
            ErrorKind::CapabilityNotImplementedSupportDirectionNodeAvailable { f0 } => format!("an inclined support direction on node `{f0}` is only available in two-dimensional documents"),
            ErrorKind::CapabilityNotImplementedInfluenceLineModelsTwo { .. } => "influence line analysis is only implemented for two-dimensional models".to_owned(),
            ErrorKind::CliInvalidOption { f0 } => format!("unknown element type `{f0}`; valid values are `truss`, `beam` or `beam3d`"),
            ErrorKind::CliInvalidUnits { f0 } => format!("unsupported units `{f0}`; valid values are `mm` or `m`"),
            ErrorKind::CliUnknownFormat { f0 } => format!("unknown export format `{f0}`; only csv, vtk, md, html, svg or pdf is supported"),
            ErrorKind::CombinationDuplicatePattern { f0, f1 } => format!("load combination `{f0}` references pattern `{f1}` more than once"),
            ErrorKind::CombinationInvalidFactorNameLoadsGravityFactors { f0, f1, f2, f3 } => format!("load combination `{f0}` factors must be finite (loads={f1}, gravity={f2}, thermal={f3})"),
            ErrorKind::CombinationInvalidFactorPatternNameFactorLoad { f0, f1 } => format!("pattern `{f0}` of load combination `{f1}` requires a finite factor"),
            ErrorKind::CombinationInvalidFactorFactorsLoadCombinationFinite { f0 } => format!("load combination `{f0}` factors must be finite"),
            ErrorKind::CombinationInvalidFactorLoadsGravityThermalFactors { f0 } => format!("load combination `{f0}` requires finite loads, gravity and thermal factors"),
            ErrorKind::CombinationInvalidFactorThermalFactorLoadCombination { f0 } => format!("load combination `{f0}` requires a finite thermal factor"),
            ErrorKind::CombinationInvalidFactorPatternFactorLoadCombination { f0, f1 } => format!("pattern `{f0}` of load combination `{f1}` requires a finite factor"),
            ErrorKind::CombinationInvalidNameNonLoadCombinationEmpty { .. } => "a load combination requires a non-empty name".to_owned(),
            ErrorKind::CombinationInvalidNameReferencesPatternLoadCombination { f0 } => format!("load combination `{f0}` references a pattern with an empty name"),
            ErrorKind::CombinationNoneBucklingLoadCombinationsDefined { .. } => "no load combinations are defined; add at least one combination before solving buckling".to_owned(),
            ErrorKind::CombinationNoneLoadCombinationsDefinedAdd { .. } => "no load combinations are defined; add at least one combination before solving".to_owned(),
            ErrorKind::CombinationUnknownPattern { f0, f1 } => format!("load combination `{f0}` references unknown load pattern `{f1}`"),
            ErrorKind::CombinationUnknownNameNapi { name } => format!("no load combination named `{name}` exists"),
            ErrorKind::DocumentDimension { f0 } => format!("document dimension must be 2 or 3, but is {f0}"),
            ErrorKind::DocumentDimensionMismatchAddIdZSet { f0, f1 } => format!("a two-dimensional document cannot add node `{f0}` with z={f1}; set dimension to 3 first"),
            ErrorKind::DocumentDimensionMismatchMoveIdZSet { f0, f1 } => format!("a two-dimensional document cannot move node `{f0}` to z={f1}; set dimension to 3 first"),
            ErrorKind::DocumentDimensionMismatchUsesThereforeBeam3dId { f0 } => format!("element `{f0}` uses beam3d and therefore requires a dimension=3 document"),
            ErrorKind::DocumentDimensionMismatchNonZeroGzSet { f0 } => format!("a two-dimensional document cannot set a non-zero gz (currently gz={f0}); set dimension to 3 first"),
            ErrorKind::DocumentDimensionMismatchLoadApplyZSet { f0 } => format!("a two-dimensional document cannot apply a Z load (node `{f0}`); set dimension to 3 first"),
            ErrorKind::DocumentDimensionMismatchTranslationConstrainZSet { f0 } => format!("a two-dimensional document cannot constrain Z translation of node `{f0}`; set dimension to 3 first"),
            ErrorKind::DocumentDimensionMismatchRxRyConstrainRotation { f0 } => format!("a two-dimensional document cannot constrain the rx or ry rotation of node `{f0}`; set dimension to 3 first"),
            ErrorKind::DocumentDimensionMismatchInclinedSupportDirectionDocuments { f0 } => format!("an inclined support direction is only available in two-dimensional documents; node `{f0}` cannot use it in this document"),
            ErrorKind::DocumentDimensionMismatchKzSpringApplySet { f0 } => format!("a two-dimensional document cannot apply a kz spring to node `{f0}`; set dimension to 3 first"),
            ErrorKind::DocumentDimensionMismatchKrRotationalSpringsSpring { f0 } => format!("a three-dimensional document cannot apply a kr spring to node `{f0}`; rotational springs are only available at two-dimensional beam nodes"),
            ErrorKind::DocumentDimensionMismatchDisplacementPrescribeZSet { f0 } => format!("a two-dimensional document cannot prescribe a Z displacement for node `{f0}`; set dimension to 3 first"),
            ErrorKind::DocumentDimensionMismatchRzPrescribedRotationsPrescribe { f0 } => format!("a three-dimensional document cannot prescribe an rz rotation for node `{f0}`; prescribed rotations are only available at two-dimensional beam nodes"),
            ErrorKind::DocumentDimensionMismatchMxMyMomentApply { f0 } => format!("a two-dimensional document cannot apply an mx or my moment (node `{f0}`); set dimension to 3 first"),
            ErrorKind::DocumentDimensionMismatchBeam3dThreeDimensionalDocument { f0 } => format!("beam3d element `{f0}` requires a three-dimensional document"),
            ErrorKind::DocumentInvalidGravity { .. } => "gravity acceleration g components must be finite".to_owned(),
            ErrorKind::DocumentParse { f0 } => format!("cannot parse .ocae JSON: {f0}"),
            ErrorKind::DocumentSerializeLibrarySerializeError { f0 } => format!("cannot serialize the library: {f0}"),
            ErrorKind::DocumentSerializeDocumentSerializeError { f0 } => format!("cannot serialize document: {f0}"),
            ErrorKind::DocumentSerializeResultSerializeError { f0 } => format!("cannot serialize result: {f0}"),
            ErrorKind::DocumentSerializeHeatResultSerializeError { f0 } => format!("cannot serialize heat result: {f0}"),
            ErrorKind::DocumentSerializeModalResultSerializeError { f0 } => format!("cannot serialize modal result: {f0}"),
            ErrorKind::DocumentSerializeBucklingResultSerializeError { f0 } => format!("cannot serialize buckling result: {f0}"),
            ErrorKind::DocumentSerializeBucklingCombinationResultSerialize { f0 } => format!("cannot serialize buckling combination result: {f0}"),
            ErrorKind::DocumentSerializeInternalForceResultSerialize { f0 } => format!("cannot serialize internal force result: {f0}"),
            ErrorKind::DocumentSerializeReactionSummarySerializeError { f0 } => format!("cannot serialize reaction summary: {f0}"),
            ErrorKind::DocumentSerializeStressResultSerializeError { f0 } => format!("cannot serialize stress result: {f0}"),
            ErrorKind::DocumentSerializeDeflectionResultSerializeError { f0 } => format!("cannot serialize deflection result: {f0}"),
            ErrorKind::DocumentSerializeInfluenceLineResultSerialize { f0 } => format!("cannot serialize influence line result: {f0}"),
            ErrorKind::DocumentSerializeTrainInfluenceLineResult { f0 } => format!("cannot serialize influence line train result: {f0}"),
            ErrorKind::DocumentSerializeNodalStressResultSerialize { f0 } => format!("cannot serialize nodal stress result: {f0}"),
            ErrorKind::DocumentSerializeLoadCaseSummarySerialize { f0 } => format!("cannot serialize load-case summary: {f0}"),
            ErrorKind::DocumentSerializeModelSummarySerializeError { f0 } => format!("cannot serialize model summary: {f0}"),
            ErrorKind::DocumentSerializeCombinationResultSerializeError { f0 } => format!("cannot serialize combination result: {f0}"),
            ErrorKind::DocumentSerializeEnvelopeReportSerializeError { f0 } => format!("cannot serialize envelope report: {f0}"),
            ErrorKind::DocumentSerializeSpectrumResponseResultSerialize { f0 } => format!("cannot serialize response-spectrum result: {f0}"),
            ErrorKind::DocumentSerializeFrequencyResponseResultSerialize { f0 } => format!("cannot serialize frequency-response result: {f0}"),
            ErrorKind::DocumentSerializeConstructionStageResultSerialize { f0 } => format!("cannot serialize construction-stage result: {f0}"),
            ErrorKind::DocumentSerializeNonlinearResultSerializeError { f0 } => format!("cannot serialize nonlinear result: {f0}"),
            ErrorKind::DocumentSerializeTensionResultSerializeError { f0 } => format!("cannot serialize tension-only result: {f0}"),
            ErrorKind::DocumentSerializeMatrixReportSerializeError { f0 } => format!("cannot serialize matrix report: {f0}"),
            ErrorKind::ElementDegenerateIdIdenticalStartEnd { f0 } => format!("element `{f0}` must not have identical start and end nodes"),
            ErrorKind::ElementDegenerateNeedsReconnectId { f0 } => format!("element `{f0}` needs at least one of `from` or `to` to reconnect"),
            ErrorKind::ElementDegenerateMergingWouldCollapseZero { f0, f1, f2 } => format!("merging `{f0}` into `{f1}` would collapse element `{f2}` to zero length"),
            ErrorKind::ElementDegenerateIdenticalStartEndNodes { f0 } => format!("element `{f0}` must not have identical start and end nodes"),
            ErrorKind::ElementDistributedLoadRequiresBeamInsteadIdCarryW { f0 } => format!("element `{f0}` is a truss element and cannot carry distributed load w; use a beam element instead"),
            ErrorKind::ElementDistributedLoadRequiresBeamSpanIdCarryTruss { f0 } => format!("element `{f0}` is a truss element and cannot carry a distributed load span"),
            ErrorKind::ElementDistributedLoadRequiresBeamAppliedElementsWBeam { f0 } => format!("element `{f0}` is a truss element; distributed load w can only be applied to beam elements"),
            ErrorKind::ElementDuplicateId { f0 } => format!("element `{f0}` already exists"),
            ErrorKind::ElementGradientRequiresBeamIdTrussCarryGradient { f0 } => format!("element `{f0}` is a truss element and cannot carry a temperature gradient; use a beam element"),
            ErrorKind::ElementGradientRequiresBeamGradientsImplementedTwoDimensional { f0 } => format!("temperature gradients are only implemented for two-dimensional beam elements (element `{f0}`)"),
            ErrorKind::ElementInactiveDof { f0 } => format!("degree-of-freedom slot {f0} does not exist in the active global system"),
            ErrorKind::ElementInvalidDistributedLoadWIdDistributedLoad { f0 } => format!("distributed load w of element `{f0}` must be finite"),
            ErrorKind::ElementInvalidDistributedLoadNameIdDistributedLoad { f0, f1 } => format!("distributed load {f0} of element `{f1}` must be finite"),
            ErrorKind::ElementInvalidDistributedLoadWDistributedLoadFinite { f0 } => format!("distributed load w of element `{f0}` must be finite"),
            ErrorKind::ElementInvalidDistributedLoadNameDistributedLoadFinite { f0, f1 } => format!("distributed load {f0} of element `{f1}` must be finite"),
            ErrorKind::ElementInvalidFractionSplitFractionStrictlyBetween { f0, f1 } => format!("split fraction of element `{f0}` must be finite and strictly between 0 and 1 (currently {f1})"),
            ErrorKind::ElementInvalidFractionSplittingProduceCoordinatesId { f0, f1 } => format!("splitting element `{f0}` at {f1} does not produce finite coordinates"),
            ErrorKind::ElementInvalidInertiaValueBeamIdInertia { f0, f1 } => format!("beam element `{f0}` inertia must be positive and finite (currently {f1})"),
            ErrorKind::ElementInvalidInertiaExplicitBeamMaterialSection { f0 } => format!("beam element `{f0}` requires an explicit positive inertia or a material section that provides one"),
            ErrorKind::ElementInvalidInertiaValueBeam3dIdInertia { f0, f1 } => format!("beam3d element `{f0}` inertia must be positive and finite (currently {f1})"),
            ErrorKind::ElementInvalidInertiaExplicitMaterialSectionProvides { f0 } => format!("beam3d element `{f0}` requires an explicit positive inertia or a material section that provides one"),
            ErrorKind::ElementInvalidInertiaInertiaweakBeam3dIdFinite { f0 } => format!("beam3d element `{f0}` inertiaWeak must be positive and finite"),
            ErrorKind::ElementInvalidInertiaBeamFiniteInertiaPositive { f0 } => format!("beam element `{f0}` requires a positive finite inertia"),
            ErrorKind::ElementInvalidInertiaBeamMaterialSectionProvides { f0 } => format!("beam element `{f0}` requires a positive finite inertia, or a material section that provides one"),
            ErrorKind::ElementInvalidInertiaMaterialSectionProvidesBeam3d { f0 } => format!("beam3d element `{f0}` requires a positive finite inertia, or a material section that provides one"),
            ErrorKind::ElementInvalidInertiaInertiaweakBeam3dFinitePositive { f0 } => format!("beam3d element `{f0}` inertiaWeak must be positive and finite"),
            ErrorKind::ElementInvalidLoadSpanNeedsNeitherIdBoth { f0 } => format!("element `{f0}` needs both `distributed_load_from` and `distributed_load_to`, or neither"),
            ErrorKind::ElementInvalidLoadSpanIdSatisfySpanStart { f0, f1, f2 } => format!("load span of element `{f0}` must satisfy 0 <= start < end <= 1 (currently {f1}..{f2})"),
            ErrorKind::ElementInvalidLoadSpanSatisfySpanStartEnd { f0, f1, f2 } => format!("load span of element `{f0}` must satisfy 0 <= start < end <= 1 (currently {f1}..{f2})"),
            ErrorKind::ElementInvalidLoadSpanDeclareFractionBothDistributed { f0 } => format!("element `{f0}` must declare both the start and the end fraction of a distributed load span"),
            ErrorKind::ElementInvalidLoadSpanBindingPair => "`distributedLoadFrom` and `distributedLoadTo` must be supplied together".to_owned(),
            ErrorKind::ElementInvalidOrientationIdFiniteVectorOrientation { f0 } => format!("orientation vector of element `{f0}` must be finite"),
            ErrorKind::ElementInvalidOrientationZeroIdVectorOrientation { f0 } => format!("orientation vector of element `{f0}` must not be zero"),
            ErrorKind::ElementInvalidOrientationParallelMemberAxisId { f0 } => format!("orientation vector of element `{f0}` must not be parallel to the member axis"),
            ErrorKind::ElementInvalidOrientationAngleIdFiniteOrientation { f0 } => format!("orientation angle of element `{f0}` must be finite"),
            ErrorKind::ElementInvalidOrientationFiniteVectorOrientation { .. } => "orientation vector must be finite".to_owned(),
            ErrorKind::ElementInvalidOrientationZeroVectorOrientation { .. } => "orientation vector must not be zero".to_owned(),
            ErrorKind::ElementInvalidOrientationParallelMemberAxisVector { .. } => "orientation vector must not be parallel to the member axis".to_owned(),
            ErrorKind::ElementInvalidOrientationAngleFiniteOrientation { .. } => "orientation angle must be finite".to_owned(),
            ErrorKind::ElementInvalidRelease { f0 } => format!("release of element `{f0}` must free at least one end; use `null` to remove it"),
            ErrorKind::ElementInvalidTemperature { f0 } => format!("temperature change of element `{f0}` must be finite"),
            ErrorKind::ElementInvalidTemperatureGradientIdTemperatureGradientFinite { f0 } => format!("temperature gradient of element `{f0}` must be finite"),
            ErrorKind::ElementInvalidTemperatureGradientTemperatureGradientFinite { f0 } => format!("temperature gradient of element `{f0}` must be finite"),
            ErrorKind::ElementInvalidTorsionValueIdFiniteBeam3d { f0, f1 } => format!("beam3d element `{f0}` torsion constant J must be positive and finite (currently {f1})"),
            ErrorKind::ElementInvalidTorsionExplicitIdMaterialSection { f0 } => format!("beam3d element `{f0}` requires an explicit positive torsion constant J or a material section that provides one"),
            ErrorKind::ElementInvalidTorsionFiniteMaterialSectionProvides { f0 } => format!("beam3d element `{f0}` requires a positive finite torsion constant J, or a material section that provides one"),
            ErrorKind::ElementMissingDistributedLoad { f0 } => format!("element `{f0}` must declare a distributed load before its span can be limited"),
            ErrorKind::ElementReleaseRequiresBeam { f0 } => format!("element `{f0}` is a truss element and cannot have end releases; use a beam or beam3d element"),
            ErrorKind::ElementSplitUnsupportedLoadPartialSpanDistributedLoad { f0 } => format!("element `{f0}` carries a partial-span distributed load that cannot be split losslessly"),
            ErrorKind::ElementSplitUnsupportedLoadLinearlyVaryingDistributedLoad { f0 } => format!("element `{f0}` carries a linearly varying distributed load that cannot be split losslessly"),
            ErrorKind::ElementSplitUnsupportedLoadThroughDepthTemperatureGradient { f0 } => format!("element `{f0}` carries a through-depth temperature gradient that cannot be split losslessly"),
            ErrorKind::ElementTensionOnlyRequiresTruss { f0 } => format!("element `{f0}` is a beam element and cannot be tension-only; the tension-only flag is limited to truss elements"),
            ErrorKind::ElementUnknownIdId { f0 } => format!("unknown element `{f0}`"),
            ErrorKind::ElementUnknownIdTrack { f0 } => format!("unknown element `{f0}`"),
            ErrorKind::ElementUnknownIdReason3 { f0 } => format!("unknown element `{f0}`"),
            ErrorKind::ElementUnknownIdEvaluated { f0 } => format!("unknown element `{f0}`"),
            ErrorKind::ElementUnknownNodeIdReferencesNode { f0, f1 } => format!("element `{f0}` references unknown node `{f1}`"),
            ErrorKind::ElementUnknownNodeReason2 { f0, f1 } => format!("element `{f0}` references unknown node `{f1}`"),
            ErrorKind::ElementUnknownNodeReason3 { f0, f1 } => format!("element `{f0}` references unknown node `{f1}`"),
            ErrorKind::ElementUnknownNodeReferencesNode { f0, f1 } => format!("element `{f0}` references unknown node `{f1}`"),
            ErrorKind::ElementUnknownNodeReason5 { f0 } => format!("element `{f0}` references an unknown node"),
            ErrorKind::ElementZeroLengthMovingNodeWouldCollapse { f0, f1 } => format!("moving node `{f0}` would collapse element `{f1}` to zero length"),
            ErrorKind::ElementZeroLengthIdZeroLength { f0 } => format!("element `{f0}` has zero length"),
            ErrorKind::ElementZeroLengthSplittingSegmentWouldCollapse { f0, f1 } => format!("splitting element `{f0}` at {f1} would collapse a segment to zero length"),
            ErrorKind::ElementZeroLengthZeroLength { f0 } => format!("element `{f0}` has zero length"),
            ErrorKind::ExportInvalidContourUnsupportedQuantityOtherValid { f0 } => format!("unsupported contour quantity `{f0}`; valid values are `axial`, `shear`, `moment` or `displacement`"),
            ErrorKind::ExportInvalidContourOptionAppliesSvgPdf { f0 } => format!("the contour option only applies to SVG and PDF export, not `{f0}`"),
            ErrorKind::ExportInvalidDrawingUnsupportedKindOtherValid { f0 } => format!("unsupported drawing kind `{f0}`; valid values are `forces`, `shear`, `moment`, `displacement`, `reactions`, `overlay`, `modal`, `envelope` or `summary`"),
            ErrorKind::ExportInvalidDrawingOptionAppliesPdfSvg { f0 } => format!("the drawing option only applies to SVG and PDF export, not `{f0}`"),
            ErrorKind::ExportInvalidDrawingContourOptionsCombinedSvg { .. } => "the drawing and contour options cannot be combined in one SVG export".to_owned(),
            ErrorKind::ExportInvalidModelCoordinatesFiniteDrawnSvg { .. } => "node coordinates must be finite before an SVG can be drawn".to_owned(),
            ErrorKind::ExportInvalidModelModeShapesCarryEntry { .. } => "mode shapes must carry one entry per model node before an SVG can be drawn".to_owned(),
            ErrorKind::ExportInvalidModelExportFindSvgNode { f0, f1 } => format!("SVG export cannot find node `{f0}` for element `{f1}`"),
            ErrorKind::ExportInvalidModelVtkExportFindNode { f0, f1 } => format!("VTK export cannot find node `{f0}` for element `{f1}`"),
            ErrorKind::ExportInvalidScale { f0 } => format!("the deformed-shape scale must be a finite positive number, but is {f0}"),
            ErrorKind::ExportMismatchNodesSolutionMatchModel { .. } => "solution nodes do not match the model nodes; cannot export".to_owned(),
            ErrorKind::ExportMismatchCountSolutionMatchModel { .. } => "solution element count does not match the model; cannot export".to_owned(),
            ErrorKind::ExportNoBeamDiagramForceModelMembersDiagram { .. } => "the model has no members, so there is no force diagram to draw".to_owned(),
            ErrorKind::ExportNoBeamDiagramModelMembersDiagramDraw { .. } => "the model has no members, so there is no diagram to draw".to_owned(),
            ErrorKind::ExportNoEnvelope { .. } => "the envelope report has no member results to draw".to_owned(),
            ErrorKind::ExportNoModes { .. } => "the modal analysis produced no usable mode shape to draw".to_owned(),
            ErrorKind::ExportNoReactions { .. } => "the model has no supports, so there is no reaction to draw".to_owned(),
            ErrorKind::ExportNoSolutionDisplacementDrawModelNodes { .. } => "the model has no nodes, so there is no displacement to draw".to_owned(),
            ErrorKind::ExportNoSolutionReactionDrawModelNodes { .. } => "the model has no nodes, so there is no reaction to draw".to_owned(),
            ErrorKind::ExportNoSolutionOverlayShapeModelNodes { .. } => "the model has no nodes, so there is no shape to overlay".to_owned(),
            ErrorKind::ExportNoSolutionModeShapeDrawModel { .. } => "the model has no nodes, so there is no mode shape to draw".to_owned(),
            ErrorKind::ExportNoSolutionSummaryDrawModelNodes { .. } => "the model has no nodes, so there is no summary to draw".to_owned(),
            ErrorKind::ExportNoSolutionShapeDrawModelNodes { .. } => "the model has no nodes, so there is no shape to draw".to_owned(),
            ErrorKind::FileExists { f0 } => format!("file `{f0}` already exists; delete it or choose another path"),
            ErrorKind::HeatInvalidAmbientAmbientTemperatureFinite { f0 } => format!("ambient temperature must be finite (currently {f0})"),
            ErrorKind::HeatInvalidAmbientReason2 { f0 } => format!("ambient temperature must be finite (currently {f0})"),
            ErrorKind::HeatInvalidConvectionIdConvectionCoefficientPositive { f0, f1 } => format!("convection coefficient of element `{f0}` must be positive and finite (currently {f1})"),
            ErrorKind::HeatInvalidConvectionReason2 { f0, f1 } => format!("convection coefficient of element `{f0}` must be positive and finite (currently {f1})"),
            ErrorKind::HeatInvalidConvectionConvectionCoefficientPositiveFinite { f0, f1 } => format!("convection coefficient of element `{f0}` must be positive and finite (currently {f1})"),
            ErrorKind::HeatInvalidPerimeterIdPerimeterPositiveFinite { f0, f1 } => format!("perimeter of element `{f0}` must be positive and finite (currently {f1})"),
            ErrorKind::HeatInvalidPerimeterReason2 { f0, f1 } => format!("perimeter of element `{f0}` must be positive and finite (currently {f1})"),
            ErrorKind::HeatInvalidPerimeterPerimeterPositiveFinite { f0, f1 } => format!("perimeter of element `{f0}` must be positive and finite (currently {f1})"),
            ErrorKind::HeatMissingAmbient { .. } => "surface convection requires a finite model ambient temperature".to_owned(),
            ErrorKind::HeatMissingPerimeter { f0 } => format!("element `{f0}` declares convection but no perimeter"),
            ErrorKind::HeatNoFixedTemperatureSteadyStateNodeHeat { .. } => "steady-state heat conduction requires at least one node with a fixed temperature".to_owned(),
            ErrorKind::HeatNoFixedTemperatureMatrixSingularEveryConnected { .. } => "the conduction matrix is singular; every connected component needs at least one fixed temperature".to_owned(),
            ErrorKind::HeatNoFixedTemperatureSolutionFiniteCheckTemperatures { .. } => "the temperature solution is not finite; check the fixed temperatures and heat flows".to_owned(),
            ErrorKind::ImportAbaqusDuplicateElement { f0, f1 } => format!("line {f0}: element `{f1}` is defined more than once"),
            ErrorKind::ImportAbaqusDuplicateNode { f0, f1 } => format!("line {f0}: node `{f1}` is defined more than once"),
            ErrorKind::ImportAbaqusElementWithoutSection { f0, f1, f2 } => format!("line {f0}: element `{f1}` needs {f2} that applies to it"),
            ErrorKind::ImportAbaqusMalformedLine { f0, f1 } => format!("line {f0}: {f1}"),
            ErrorKind::ImportAbaqusNoNodes { .. } => "the input contains no `*Node` data".to_owned(),
            ErrorKind::ImportAbaqusUnknownElement { f0, f1 } => format!("line {f0}: `*Dload` references unknown element or elset `{f1}`"),
            ErrorKind::ImportAbaqusUnknownMaterial { f0, f1, f2 } => format!("line {f0}: section `{f1}` references material `{f2}` without `*Elastic` data"),
            ErrorKind::ImportAbaqusUnknownNodeIdReferencesLineNode { f0, f1, f2 } => format!("line {f0}: element `{f1}` references unknown node `{f2}`"),
            ErrorKind::ImportAbaqusUnknownNodeKeywordReferencesSetTarget { f0, f1, f2 } => format!("line {f0}: `*{f1}` references unknown node or node set `{f2}`"),
            ErrorKind::ImportAbaqusUnknownNodeContainsSetTargetId { f0, f1, f2 } => format!("line {f0}: node set `{f1}` contains unknown node `{f2}`"),
            ErrorKind::ImportAbaqusUnsupportedBeamBeamRepresentedThreeDimensional { f0, f1 } => format!("line {f0}: beam element `{f1}` cannot be represented in a three-dimensional document; B31 is two-dimensional only"),
            ErrorKind::ImportAbaqusUnsupportedBeamBeam3dMembersProducedAbaqus { f0 } => format!("line {f0}: beam3d members are not produced by the Abaqus importer"),
            ErrorKind::ImportAbaqusUnsupportedBeamSection { f0, f1 } => format!("line {f0}: beam section type `{f1}` is not supported; use `RECT` or `CIRC`"),
            ErrorKind::ImportAbaqusUnsupportedElementType { f0, f1 } => format!("line {f0}: element type `{f1}` is not supported; supported types are C3D4, C3D8, C3D8R, T3D2 and B31"),
            ErrorKind::ImportAbaqusUnsupportedInclude { f0, f1 } => format!("line {f0}: `*Include` is not supported (requested `{f1}`); inline the included file"),
            ErrorKind::InfluenceEmptyTrain { .. } => "a moving load train requires at least one axle".to_owned(),
            ErrorKind::InfluenceInvalidAxleLoad { .. } => "every axle load must be a finite force".to_owned(),
            ErrorKind::InfluenceInvalidComponent { f0, f1 } => format!("section component `{f0}` is not defined for truss element `{f1}`; only `axial` is supported"),
            ErrorKind::InfluenceInvalidPosition { f0 } => format!("influence line section position must be finite and within [0, 1] (currently {f0})"),
            ErrorKind::InfluenceInvalidStep { f0 } => format!("the train sampling step must be finite and within (0, 1] as a fraction of the track length (currently {f0})"),
            ErrorKind::InfluenceLoadsPresent { .. } => "influence line analysis requires an unloaded model; the influence line is the response to the moving unit load alone".to_owned(),
            ErrorKind::InfluenceNegativeSpacing { .. } => "every axle spacing must be finite and non-negative".to_owned(),
            ErrorKind::InfluenceSpacingMismatch { f0, f1, f2 } => format!("a train with {f0} axles requires exactly {f1} axle spacings, but {f2} were given"),
            ErrorKind::InfluenceTrackNotBeam { f0, f1 } => format!("influence line track `{f0}` must be a beam element, but it is a `{f1}` element"),
            ErrorKind::IoRead { f0, f1 } => format!("cannot read `{f0}`: {f1}"),
            ErrorKind::IoWriteCreateDirectoryError { f0, f1 } => format!("cannot create directory `{f0}`: {f1}"),
            ErrorKind::IoWriteWriteError { f0, f1 } => format!("cannot write `{f0}`: {f1}"),
            ErrorKind::IoWriteExportCreateDirectoryError { f0, f1 } => format!("cannot create export directory `{f0}`: {f1}"),
            ErrorKind::LoadInvalidHeatIdHeatFlowNode { f0, f1 } => format!("heat flow of node `{f0}` must be finite (currently {f1})"),
            ErrorKind::LoadInvalidHeatHeatFlowNodeFinite { f0, f1 } => format!("heat flow of node `{f0}` must be finite (currently {f1})"),
            ErrorKind::LoadUnknownLoadPatternLoadEntryNode { f0, f1 } => format!("load pattern `{f0}` has no load entry for node `{f1}`"),
            ErrorKind::LoadUnknownLoadRemoveNodeLoadEntry { f0 } => format!("node `{f0}` has no load entry to remove"),
            ErrorKind::LoadUnknownNode { f0 } => format!("load references unknown node `{f0}`"),
            ErrorKind::MaterialInvalidMaterialEPositive { f0, f1, f2 } => format!("E and A of material `{f0}` must be positive (currently E={f1}, A={f2})"),
            ErrorKind::MaterialInvalidCrossSectionalAreaFinite { f0, f1 } => format!("cross-sectional area of element `{f0}` must be positive and finite (currently {f1})"),
            ErrorKind::MaterialInvalidEffectiveAreaFinitePositive { f0, f1 } => format!("effective area of element `{f0}` must be positive and finite (currently {f1})"),
            ErrorKind::MaterialInvalidEValueFinitePositive { f0 } => format!("E of element `{f0}` must be a positive finite value"),
            ErrorKind::MaterialInvalidValueFinitePositive { f0 } => format!("A of element `{f0}` must be a positive finite value"),
            ErrorKind::MaterialInvalidAllowableStress { f0 } => format!("allowable stress must be positive and finite (currently {f0})"),
            ErrorKind::MaterialInvalidAlpha { f0 } => format!("coefficient of thermal expansion alpha must be finite (currently {f0})"),
            ErrorKind::MaterialInvalidConductivityThermalConductivityPositiveFinite { f0 } => format!("thermal conductivity must be positive and finite (currently {f0})"),
            ErrorKind::MaterialInvalidConductivityHeatConductionAnalysisOther { f0 } => format!("heat-conduction analysis requires a positive finite thermal conductivity (currently {f0})"),
            ErrorKind::MaterialInvalidDensityMaterialFiniteNonNegative { f0 } => format!("material density must be finite and non-negative (currently {f0})"),
            ErrorKind::MaterialInvalidDensityModalAnalysisNodalPositive { f0 } => format!("modal analysis requires a positive mass density or at least one positive nodal mass (density is {f0})"),
            ErrorKind::MaterialInvalidDensityModelSummaryFiniteNon { f0 } => format!("the model summary requires a finite non-negative mass density (currently {f0})"),
            ErrorKind::MaterialInvalidDensityGravityPositiveMassDensity { f0 } => format!("gravity requires a positive mass density (currently {f0})"),
            ErrorKind::MaterialInvalidPoisson { f0 } => format!("material Poisson's ratio must be finite and inside (-1, 0.5) (currently {f0})"),
            ErrorKind::MaterialInvalidSectionIDepthHalfFlange { .. } => "i-section flange thickness must be smaller than half the depth".to_owned(),
            ErrorKind::MaterialInvalidSectionIWebWidthFlange { .. } => "i-section web thickness must be smaller than the flange width".to_owned(),
            ErrorKind::MaterialInvalidSectionBoxWallHeightHalf { .. } => "box section wall thickness must be smaller than half of the width and half of the height".to_owned(),
            ErrorKind::MaterialInvalidSectionTubeOuterDiameterGreater { .. } => "tube outer diameter must be greater than its inner diameter".to_owned(),
            ErrorKind::MaterialInvalidSectionChannelDepthHalfFlange { .. } => "channel section flange thickness must be smaller than half the depth".to_owned(),
            ErrorKind::MaterialInvalidSectionChannelWebWidthFlange { .. } => "channel section web thickness must be smaller than the flange width".to_owned(),
            ErrorKind::MaterialInvalidSectionShapeNamePositiveFinite { f0, f1, f2 } => format!("{f0} section `{f1}` must be positive and finite (currently {f2})"),
            ErrorKind::MaterialInvalidShearMaterialValueShearModulus { f0 } => format!("material shear modulus must be positive and finite (currently {f0})"),
            ErrorKind::MaterialInvalidShearDerivedSupplyExplicitShear { .. } => "the derived shear modulus must be positive and finite; supply an explicit shear modulus".to_owned(),
            ErrorKind::MaterialMissingAlphaChangeDeclaresTemperatureMaterial { f0 } => format!("element `{f0}` declares a temperature change but the material does not define a finite coefficient of thermal expansion (alpha)"),
            ErrorKind::MaterialMissingAlphaGradientDeclaresTemperatureMaterial { f0 } => format!("element `{f0}` declares a temperature gradient but the material does not define a finite coefficient of thermal expansion (alpha)"),
            ErrorKind::MaterialMissingSectionElementsProvideExtremeFibre { .. } => "stress recovery for beam elements requires a parametric material section (`material.section`) to provide the extreme-fibre distance".to_owned(),
            ErrorKind::MaterialMissingSectionNeedsBeamParametricStress { f0 } => format!("beam element `{f0}` needs a parametric material section for stress recovery"),
            ErrorKind::MaterialMissingSectionDeclaresTemperatureGradientDefine { f0 } => format!("element `{f0}` declares a temperature gradient but the material does not define a section depth"),
            ErrorKind::MaterialUnknownPreset { f0, f1 } => format!("unknown material preset `{f0}`; valid presets are {f1}"),
            ErrorKind::ModalNoModes { .. } => "modal analysis returned no positive eigenvalue for the frequency response".to_owned(),
            ErrorKind::ModalZeroMassRowDegreeFreedomDof { f0 } => format!("degree of freedom {f0} has zero mass; modal analysis is not possible"),
            ErrorKind::ModalZeroMassColumnDegreeFreedomDof { f0 } => format!("degree of freedom {f0} has zero mass; modal analysis is not possible"),
            ErrorKind::ModelMechanismPivotNearZeroStiffness { .. } => "free stiffness matrix is singular (pivot near zero); the structure is under-constrained or contains a mechanism".to_owned(),
            ErrorKind::ModelMechanismSolutionNonFiniteValues { .. } => "solution contains non-finite values; the structure is numerically singular".to_owned(),
            ErrorKind::ModelMechanismModalDegreesFreedomAvailable { .. } => "no free degrees of freedom available for modal analysis".to_owned(),
            ErrorKind::ModelMechanismUnconstrainedBucklingDegreesFreedom { .. } => "no unconstrained degrees of freedom are available for buckling analysis".to_owned(),
            ErrorKind::ModelMechanismPositiveDefiniteProceedStiffness { .. } => "the free stiffness matrix is not positive definite: the structure is under-constrained or contains a mechanism, so buckling analysis cannot proceed".to_owned(),
            ErrorKind::ModelMechanismNonlinearDegreesFreedomAvailable { .. } => "no free degrees of freedom available for nonlinear analysis".to_owned(),
            ErrorKind::ModelNoElements { .. } => "the model requires at least 1 element".to_owned(),
            ErrorKind::ModelNoNodes { .. } => "the model requires at least 1 node".to_owned(),
            ErrorKind::NodeDuplicateId { f0 } => format!("node `{f0}` already exists"),
            ErrorKind::NodeInvalidCoordinateNeedsMoveIdX { f0 } => format!("node `{f0}` needs at least one of x, y or z to move"),
            ErrorKind::NodeInvalidCoordinateCoordinatesIdFiniteX { f0, f1, f2, f3 } => format!("coordinates of node `{f0}` must be finite (x={f1}, y={f2}, z={f3})"),
            ErrorKind::NodeInvalidCoordinateSummaryProducedFiniteCoordinates { f0 } => format!("node `{f0}` must have finite coordinates before a summary can be produced"),
            ErrorKind::NodeInvalidMassIdMassNodeFinite { f0, f1 } => format!("mass of node `{f0}` must be finite and non-negative (currently {f1})"),
            ErrorKind::NodeInvalidMassMassNodeFiniteNon { f0, f1 } => format!("mass of node `{f0}` must be finite and non-negative (currently {f1})"),
            ErrorKind::NodeInvalidTemperatureIdFixedTemperatureNode { f0 } => format!("fixed temperature of node `{f0}` must be finite"),
            ErrorKind::NodeInvalidTemperatureFixedTemperatureNodeFinite { f0 } => format!("fixed temperature of node `{f0}` must be finite"),
            ErrorKind::NodeMergeInvalid { f0 } => format!("a node cannot be merged into itself (`{f0}`)"),
            ErrorKind::NodeReferencedByElement { f0, f1 } => format!("node `{f0}` is used by element `{f1}`; remove the element first"),
            ErrorKind::NodeReferencedByLoad { f0 } => format!("node `{f0}` still has a load entry; remove the load first"),
            ErrorKind::NodeReferencedBySupport { f0 } => format!("node `{f0}` still has a support entry; remove the support first"),
            ErrorKind::NodeUnknownIdIdNode { f0 } => format!("unknown node `{f0}`"),
            ErrorKind::NodeUnknownIdNode { f0 } => format!("unknown node `{f0}`"),
            ErrorKind::NodeUnknownIdReason3 { f0 } => format!("unknown node `{f0}`"),
            ErrorKind::NodeUnknownIdReason4 { f0 } => format!("unknown node `{f0}`"),
            ErrorKind::PatternInvalidName { .. } => "a load pattern requires a non-empty name".to_owned(),
            ErrorKind::PatternUnknownPattern { f0 } => format!("no load pattern `{f0}` exists"),
            ErrorKind::ResultNoReaction { f0 } => format!("node `{f0}` has no support reaction"),
            ErrorKind::ResultUnknownElement { f0 } => format!("the solution has no element `{f0}`"),
            ErrorKind::ResultUnknownNode { f0 } => format!("the solution has no node `{f0}`"),
            ErrorKind::SectionInvalidDimensionsITfHalfFlange { f0, f1 } => format!("i section flange thickness must be smaller than half the height (tf={f0}, h={f1})"),
            ErrorKind::SectionInvalidDimensionsIWebTwB { f0, f1 } => format!("i section web thickness must be smaller than the flange width (tw={f0}, b={f1})"),
            ErrorKind::SectionInvalidDimensionsRectangularTubeWallHalf { f0, f1, f2 } => format!("rectangular tube wall thickness must be smaller than half of the width and half of the height (t={f0}, b={f1}, h={f2})"),
            ErrorKind::SectionInvalidDimensionsChannelTfHalfFlange { f0, f1 } => format!("channel section flange thickness must be smaller than half the height (tf={f0}, h={f1})"),
            ErrorKind::SectionInvalidDimensionsChannelWebTwB { f0, f1 } => format!("channel section web thickness must be smaller than the flange width (tw={f0}, b={f1})"),
            ErrorKind::SectionInvalidDimensionsAngleWHeightWidth { f0, f1, f2 } => format!("angle section thickness must be smaller than the height and the width (t={f0}, h={f1}, w={f2})"),
            ErrorKind::SectionInvalidDimensionsTfTFlangeHeight { f0, f1 } => format!("t section flange thickness must be smaller than the height (tf={f0}, h={f1})"),
            ErrorKind::SectionInvalidDimensionsWebTwBT { f0, f1 } => format!("t section web thickness must be smaller than the flange width (tw={f0}, b={f1})"),
            ErrorKind::SectionInvalidDimensionsZWWidthT { f0, f1 } => format!("z section thickness must be smaller than the width (t={f0}, w={f1})"),
            ErrorKind::SectionInvalidDimensionsZHalfHeightT { f0, f1 } => format!("z section thickness must be smaller than half the height (t={f0}, h={f1})"),
            ErrorKind::SectionInvalidDimensionsShapeNamePositiveFinite { f0, f1, f2 } => format!("{f0} section `{f1}` must be positive and finite (currently {f2})"),
            ErrorKind::SectionInvalidPolygon { f0, f1 } => format!("polygon vertex ({f0}, {f1}) must have finite coordinates"),
            ErrorKind::SectionInvalidSecondMomentsFiniteIxySectionSecond { f0, f1, f2 } => format!("section second moments must be finite (ix={f0}, iy={f1}, ixy={f2})"),
            ErrorKind::SectionInvalidSecondMomentsPositiveSectionSecondMoments { f0, f1 } => format!("section second moments `ix` and `iy` must be positive (ix={f0}, iy={f1})"),
            ErrorKind::SectionInvalidSecondMomentsSemidefiniteNonNegativePositive { f0, f1, f2, f3 } => format!("section second moments are not positive semidefinite: ix*iy - ixy^2 = {f0} must be non-negative (ix={f1}, iy={f2}, ixy={f3})"),
            ErrorKind::SectionPolygonDegenerateNeedsDistinctVerticesGot { f0 } => format!("a polygon section needs at least 3 distinct vertices, got {f0}"),
            ErrorKind::SectionPolygonDegenerateAreaTooSmallCompute { f0 } => format!("polygon section area is too small to compute section properties (signed area {f0})"),
            ErrorKind::SectionPolygonSelfIntersecting { .. } => "polygon section edges intersect; the vertex list must form a simple closed polygon".to_owned(),
            ErrorKind::SectionPolygonTooFewVertices { f0 } => format!("a polygon section needs at least 3 vertices, got {f0}"),
            ErrorKind::SessionArgumentInvalidReason { reason } => reason.clone(),
            ErrorKind::DocumentSerializeNapiResponse { error } => error.clone(),
            ErrorKind::SessionArgumentInvalidUpdateNeedsEndpointConvection { f0 } => format!("element `{f0}` update needs at least one of the endpoint, load, temperature or convection values"),
            ErrorKind::SessionArgumentInvalidDistributedCombineClearLoad { f0 } => format!("element `{f0}` cannot combine `clear_load` with a distributed load value"),
            ErrorKind::SessionArgumentInvalidCombineClearTemperatureValue { f0 } => format!("element `{f0}` cannot combine `clear_temperature` with a temperature value"),
            ErrorKind::SessionNoDocument { .. } => "this session has no open document; call create or open first".to_owned(),
            ErrorKind::SpectrumInvalidCombination { f0 } => format!("unknown spectrum combination `{f0}`; use `srss` or `cqc`"),
            ErrorKind::SpectrumInvalidDampingCombinationCqcModalDamping { .. } => "the CQC combination requires a modal damping ratio".to_owned(),
            ErrorKind::SpectrumInvalidDampingFiniteValueCqcModal { f0 } => format!("the CQC modal damping ratio must be finite and in (0, 1] (currently {f0})"),
            ErrorKind::StageDuplicateName { f0 } => format!("construction stage `{f0}` is defined more than once"),
            ErrorKind::StageInvalidFactor { f0 } => format!("construction stage `{f0}` requires finite loads and gravity factors"),
            ErrorKind::StageInvalidName { .. } => "a construction stage requires a non-empty name".to_owned(),
            ErrorKind::StageNoElements { f0 } => format!("construction stage `{f0}` activates no element; omit `elements` to keep every element"),
            ErrorKind::StageNone { .. } => "no construction stages are defined; add at least one stage before solving".to_owned(),
            ErrorKind::StageUnknownElement { f0, f1 } => format!("construction stage `{f0}` references unknown element `{f1}`"),
            ErrorKind::SupportInvalidDirectionNxNySupportFinite { f0, f1, f2 } => format!("inclined support direction of node `{f0}` must be a finite non-zero vector (currently ({f1}, {f2}))"),
            ErrorKind::SupportInvalidDirectionAlreadyGlobalConstraintPrescribed { f0 } => format!("node `{f0}` already has a global constraint, prescribed displacement or spring; an inclined direction is a separate constraint frame"),
            ErrorKind::SupportInvalidDirectionSupportFiniteNonZero { f0 } => format!("inclined support direction of node `{f0}` must be a finite non-zero vector"),
            ErrorKind::SupportInvalidPrescribed { .. } => "prescribed displacements must be finite".to_owned(),
            ErrorKind::SupportInvalidSpringFiniteNonNegativeSpring { f0 } => format!("spring stiffness of node `{f0}` must be finite and non-negative"),
            ErrorKind::SupportInvalidSpringStrictlyPositiveSpringStiffness { f0 } => format!("spring stiffness of node `{f0}` must be strictly positive"),
            ErrorKind::SupportMergeConflict { f0, f1, f2 } => format!("nodes `{f0}` and `{f1}` cannot be merged: {f2}"),
            ErrorKind::SupportNoFreedomKxKyKzKr { .. } => "specify at least one of kx, ky, kz or kr; otherwise the spring carries no stiffness".to_owned(),
            ErrorKind::SupportNoFreedomUxUyUzDisplacement { .. } => "specify at least one of ux, uy, uz or rz; otherwise no displacement is prescribed".to_owned(),
            ErrorKind::SupportNoFreedomDxDyDzSupport { .. } => "specify at least one of dx, dy or dz; otherwise the support constrains no degree of freedom".to_owned(),
            ErrorKind::SupportNoFreedomDxDyDzRz { .. } => "specify at least one of dx, dy, dz or rz; otherwise the support constrains no degree of freedom".to_owned(),
            ErrorKind::SupportNoFreedomRxRyDxDy { .. } => "specify at least one of dx, dy, dz, rx, ry or rz; otherwise the support constrains no degree of freedom".to_owned(),
            ErrorKind::SupportUnknownNodeSupportReferencesNode { f0 } => format!("support references unknown node `{f0}`"),
            ErrorKind::SupportUnknownNodeReason2 { f0 } => format!("support references unknown node `{f0}`"),
            ErrorKind::SupportUnknownSupport { f0 } => format!("node `{f0}` has no support entry to remove"),
        }
    }

    /// Returns the CLI process exit code corresponding to this failure.
    pub fn exit_code(&self) -> i32 {
        if self.code().starts_with("capability/") { 2 } else { 1 }
    }
}

impl Serialize for CaeError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut state = serializer.serialize_struct("CaeError", 2)?;
        state.serialize_field("code", self.code())?;
        state.serialize_field("message", &self.message())?;
        state.end()
    }
}

impl fmt::Display for CaeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}: {}", self.code(), self.message())
    }
}

impl std::error::Error for CaeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match &self.kind {
            ErrorKind::AbaqusLine { error, .. } | ErrorKind::WithElement { error, .. } => Some(error.as_ref()),
            _ => None,
        }
    }
}

#[cfg(test)]
mod contract_tests {
    use super::*;

    fn values() -> Vec<CaeError> {
        vec![
            CaeError::analysis_degenerate_element(String::new(), String::new()),
            CaeError::analysis_invalid_axis_spectrum_response_axis_available(String::new(), String::new()),
            CaeError::analysis_invalid_axis_frequency_response_axis_available(String::new(), String::new()),
            CaeError::analysis_invalid_damping_modal_damping_ratio_finite(String::new()),
            CaeError::analysis_invalid_damping_steady_state_denominator_vanished(String::new()),
            CaeError::analysis_invalid_increments(),
            CaeError::analysis_invalid_iterations(),
            CaeError::analysis_invalid_modes_number_modes(),
            CaeError::analysis_invalid_modes_buckling_mode_count(),
            CaeError::analysis_invalid_options_analysis_iteration_tension(),
            CaeError::analysis_invalid_options_tolerance_finite_non_negative(String::new()),
            CaeError::analysis_invalid_points_frequency_sweep_points(String::new()),
            CaeError::analysis_invalid_points_influence_line_sampling_requested(String::new()),
            CaeError::analysis_invalid_range_non_negative_start_frequency(String::new()),
            CaeError::analysis_invalid_range_end_greater_frequency_finite(String::new(), String::new()),
            CaeError::analysis_invalid_spectrum_response_point_spectrum(),
            CaeError::analysis_invalid_spectrum_period_non_negative_finite(String::new()),
            CaeError::analysis_invalid_spectrum_acceleration_finite_spectrum(String::new()),
            CaeError::analysis_invalid_stations_internal_force_sampling_stations(String::new()),
            CaeError::analysis_invalid_stations_stress_recovery_stations_requested(String::new()),
            CaeError::analysis_invalid_stations_deflection_sampling_stations_requested(String::new()),
            CaeError::analysis_invalid_tolerance(String::new()),
            CaeError::analysis_non_finite_displacement(String::new(), String::new()),
            CaeError::analysis_non_finite_response(String::new(), String::new()),
            CaeError::analysis_not_converged(String::new(), String::new(), String::new(), String::new(), String::new()),
            CaeError::analysis_singular_tangent(String::new(), String::new()),
            CaeError::analysis_unsupported_boundary(),
            CaeError::buckling_non_finite(String::new()),
            CaeError::capability_not_implemented_kind_formulation_spatial_frame(String::new()),
            CaeError::capability_not_implemented_build_modal_self_weight(String::new()),
            CaeError::capability_not_implemented_frequency_response_inclined_supports(),
            CaeError::capability_not_implemented_buckling_member_beam3d_implemented(String::new()),
            CaeError::capability_not_implemented_stress_recovery_member_beam3d(String::new()),
            CaeError::capability_not_implemented_deflection_control_member_beam3d(String::new()),
            CaeError::capability_not_implemented_supported_geometric_nonlinear_elements(),
            CaeError::capability_not_implemented_geometric_nonlinear_inclined_supports(),
            CaeError::capability_not_implemented_instead_feature_members_linear(String::new()),
            CaeError::capability_not_implemented_d_elements_dimension_beam(String::new()),
            CaeError::capability_not_implemented_support_direction_node_available(String::new()),
            CaeError::capability_not_implemented_influence_line_models_two(),
            CaeError::cli_invalid_option(String::new()),
            CaeError::cli_invalid_units(String::new()),
            CaeError::cli_unknown_format(String::new()),
            CaeError::combination_duplicate_pattern(String::new(), String::new()),
            CaeError::combination_invalid_factor_name_loads_gravity_factors(
                String::new(),
                String::new(),
                String::new(),
                String::new(),
            ),
            CaeError::combination_invalid_factor_pattern_name_factor_load(String::new(), String::new()),
            CaeError::combination_invalid_factor_factors_load_combination_finite(String::new()),
            CaeError::combination_invalid_factor_loads_gravity_thermal_factors(String::new()),
            CaeError::combination_invalid_factor_thermal_factor_load_combination(String::new()),
            CaeError::combination_invalid_factor_pattern_factor_load_combination(String::new(), String::new()),
            CaeError::combination_invalid_name_non_load_combination_empty(),
            CaeError::combination_invalid_name_references_pattern_load_combination(String::new()),
            CaeError::combination_none_buckling_load_combinations_defined(),
            CaeError::combination_none_load_combinations_defined_add(),
            CaeError::combination_unknown_pattern(String::new(), String::new()),
            CaeError::document_dimension(String::new()),
            CaeError::document_dimension_mismatch_add_id_z_set(String::new(), String::new()),
            CaeError::document_dimension_mismatch_move_id_z_set(String::new(), String::new()),
            CaeError::document_dimension_mismatch_uses_therefore_beam3d_id(String::new()),
            CaeError::document_dimension_mismatch_non_zero_gz_set(String::new()),
            CaeError::document_dimension_mismatch_load_apply_z_set(String::new()),
            CaeError::document_dimension_mismatch_translation_constrain_z_set(String::new()),
            CaeError::document_dimension_mismatch_rx_ry_constrain_rotation(String::new()),
            CaeError::document_dimension_mismatch_inclined_support_direction_documents(String::new()),
            CaeError::document_dimension_mismatch_kz_spring_apply_set(String::new()),
            CaeError::document_dimension_mismatch_kr_rotational_springs_spring(String::new()),
            CaeError::document_dimension_mismatch_displacement_prescribe_z_set(String::new()),
            CaeError::document_dimension_mismatch_rz_prescribed_rotations_prescribe(String::new()),
            CaeError::document_dimension_mismatch_mx_my_moment_apply(String::new()),
            CaeError::document_dimension_mismatch_beam3d_three_dimensional_document(String::new()),
            CaeError::document_invalid_gravity(),
            CaeError::document_parse(String::new()),
            CaeError::document_serialize_library_serialize_error(String::new()),
            CaeError::document_serialize_document_serialize_error(String::new()),
            CaeError::document_serialize_result_serialize_error(String::new()),
            CaeError::document_serialize_heat_result_serialize_error(String::new()),
            CaeError::document_serialize_modal_result_serialize_error(String::new()),
            CaeError::document_serialize_buckling_result_serialize_error(String::new()),
            CaeError::document_serialize_buckling_combination_result_serialize(String::new()),
            CaeError::document_serialize_internal_force_result_serialize(String::new()),
            CaeError::document_serialize_reaction_summary_serialize_error(String::new()),
            CaeError::document_serialize_stress_result_serialize_error(String::new()),
            CaeError::document_serialize_deflection_result_serialize_error(String::new()),
            CaeError::document_serialize_influence_line_result_serialize(String::new()),
            CaeError::document_serialize_train_influence_line_result(String::new()),
            CaeError::document_serialize_nodal_stress_result_serialize(String::new()),
            CaeError::document_serialize_load_case_summary_serialize(String::new()),
            CaeError::document_serialize_model_summary_serialize_error(String::new()),
            CaeError::document_serialize_combination_result_serialize_error(String::new()),
            CaeError::document_serialize_envelope_report_serialize_error(String::new()),
            CaeError::document_serialize_spectrum_response_result_serialize(String::new()),
            CaeError::document_serialize_frequency_response_result_serialize(String::new()),
            CaeError::document_serialize_construction_stage_result_serialize(String::new()),
            CaeError::document_serialize_nonlinear_result_serialize_error(String::new()),
            CaeError::document_serialize_tension_result_serialize_error(String::new()),
            CaeError::document_serialize_matrix_report_serialize_error(String::new()),
            CaeError::element_degenerate_id_identical_start_end(String::new()),
            CaeError::element_degenerate_needs_reconnect_id(String::new()),
            CaeError::element_degenerate_merging_would_collapse_zero(String::new(), String::new(), String::new()),
            CaeError::element_degenerate_identical_start_end_nodes(String::new()),
            CaeError::element_distributed_load_requires_beam_instead_id_carry_w(String::new()),
            CaeError::element_distributed_load_requires_beam_span_id_carry_truss(String::new()),
            CaeError::element_distributed_load_requires_beam_applied_elements_w_beam(String::new()),
            CaeError::element_duplicate_id(String::new()),
            CaeError::element_gradient_requires_beam_id_truss_carry_gradient(String::new()),
            CaeError::element_gradient_requires_beam_gradients_implemented_two_dimensional(String::new()),
            CaeError::element_inactive_dof(String::new()),
            CaeError::element_invalid_distributed_load_w_id_distributed_load(String::new()),
            CaeError::element_invalid_distributed_load_name_id_distributed_load(String::new(), String::new()),
            CaeError::element_invalid_distributed_load_w_distributed_load_finite(String::new()),
            CaeError::element_invalid_distributed_load_name_distributed_load_finite(String::new(), String::new()),
            CaeError::element_invalid_fraction_split_fraction_strictly_between(String::new(), String::new()),
            CaeError::element_invalid_fraction_splitting_produce_coordinates_id(String::new(), String::new()),
            CaeError::element_invalid_inertia_value_beam_id_inertia(String::new(), String::new()),
            CaeError::element_invalid_inertia_explicit_beam_material_section(String::new()),
            CaeError::element_invalid_inertia_value_beam3d_id_inertia(String::new(), String::new()),
            CaeError::element_invalid_inertia_explicit_material_section_provides(String::new()),
            CaeError::element_invalid_inertia_inertiaweak_beam3d_id_finite(String::new()),
            CaeError::element_invalid_inertia_beam_finite_inertia_positive(String::new()),
            CaeError::element_invalid_inertia_beam_material_section_provides(String::new()),
            CaeError::element_invalid_inertia_material_section_provides_beam3d(String::new()),
            CaeError::element_invalid_inertia_inertiaweak_beam3d_finite_positive(String::new()),
            CaeError::element_invalid_load_span_needs_neither_id_both(String::new()),
            CaeError::element_invalid_load_span_id_satisfy_span_start(String::new(), String::new(), String::new()),
            CaeError::element_invalid_load_span_satisfy_span_start_end(String::new(), String::new(), String::new()),
            CaeError::element_invalid_load_span_declare_fraction_both_distributed(String::new()),
            CaeError::element_invalid_orientation_id_finite_vector_orientation(String::new()),
            CaeError::element_invalid_orientation_zero_id_vector_orientation(String::new()),
            CaeError::element_invalid_orientation_parallel_member_axis_id(String::new()),
            CaeError::element_invalid_orientation_angle_id_finite_orientation(String::new()),
            CaeError::element_invalid_orientation_finite_vector_orientation(),
            CaeError::element_invalid_orientation_zero_vector_orientation(),
            CaeError::element_invalid_orientation_parallel_member_axis_vector(),
            CaeError::element_invalid_orientation_angle_finite_orientation(),
            CaeError::element_invalid_release(String::new()),
            CaeError::element_invalid_temperature(String::new()),
            CaeError::element_invalid_temperature_gradient_id_temperature_gradient_finite(String::new()),
            CaeError::element_invalid_temperature_gradient_temperature_gradient_finite(String::new()),
            CaeError::element_invalid_torsion_value_id_finite_beam3d(String::new(), String::new()),
            CaeError::element_invalid_torsion_explicit_id_material_section(String::new()),
            CaeError::element_invalid_torsion_finite_material_section_provides(String::new()),
            CaeError::element_missing_distributed_load(String::new()),
            CaeError::element_release_requires_beam(String::new()),
            CaeError::element_split_unsupported_load_partial_span_distributed_load(String::new()),
            CaeError::element_split_unsupported_load_linearly_varying_distributed_load(String::new()),
            CaeError::element_split_unsupported_load_through_depth_temperature_gradient(String::new()),
            CaeError::element_tension_only_requires_truss(String::new()),
            CaeError::element_unknown_id_id(String::new()),
            CaeError::element_unknown_id_track(String::new()),
            CaeError::element_unknown_id_reason3(String::new()),
            CaeError::element_unknown_id_evaluated(String::new()),
            CaeError::element_unknown_node_id_references_node(String::new(), String::new()),
            CaeError::element_unknown_node_reason2(String::new(), String::new()),
            CaeError::element_unknown_node_reason3(String::new(), String::new()),
            CaeError::element_unknown_node_references_node(String::new(), String::new()),
            CaeError::element_unknown_node_reason5(String::new()),
            CaeError::element_zero_length_moving_node_would_collapse(String::new(), String::new()),
            CaeError::element_zero_length_id_zero_length(String::new()),
            CaeError::element_zero_length_splitting_segment_would_collapse(String::new(), String::new()),
            CaeError::element_zero_length_zero_length(String::new()),
            CaeError::export_invalid_contour_unsupported_quantity_other_valid(String::new()),
            CaeError::export_invalid_contour_option_applies_svg_pdf(String::new()),
            CaeError::export_invalid_drawing_unsupported_kind_other_valid(String::new()),
            CaeError::export_invalid_drawing_option_applies_pdf_svg(String::new()),
            CaeError::export_invalid_drawing_contour_options_combined_svg(),
            CaeError::export_invalid_model_coordinates_finite_drawn_svg(),
            CaeError::export_invalid_model_mode_shapes_carry_entry(),
            CaeError::export_invalid_model_export_find_svg_node(String::new(), String::new()),
            CaeError::export_invalid_model_vtk_export_find_node(String::new(), String::new()),
            CaeError::export_invalid_scale(String::new()),
            CaeError::export_mismatch_nodes_solution_match_model(),
            CaeError::export_mismatch_count_solution_match_model(),
            CaeError::export_no_beam_diagram_force_model_members_diagram(),
            CaeError::export_no_beam_diagram_model_members_diagram_draw(),
            CaeError::export_no_envelope(),
            CaeError::export_no_modes(),
            CaeError::export_no_reactions(),
            CaeError::export_no_solution_displacement_draw_model_nodes(),
            CaeError::export_no_solution_reaction_draw_model_nodes(),
            CaeError::export_no_solution_overlay_shape_model_nodes(),
            CaeError::export_no_solution_mode_shape_draw_model(),
            CaeError::export_no_solution_summary_draw_model_nodes(),
            CaeError::export_no_solution_shape_draw_model_nodes(),
            CaeError::file_exists(String::new()),
            CaeError::heat_invalid_ambient_ambient_temperature_finite(String::new()),
            CaeError::heat_invalid_ambient_reason2(String::new()),
            CaeError::heat_invalid_convection_id_convection_coefficient_positive(String::new(), String::new()),
            CaeError::heat_invalid_convection_reason2(String::new(), String::new()),
            CaeError::heat_invalid_convection_convection_coefficient_positive_finite(String::new(), String::new()),
            CaeError::heat_invalid_perimeter_id_perimeter_positive_finite(String::new(), String::new()),
            CaeError::heat_invalid_perimeter_reason2(String::new(), String::new()),
            CaeError::heat_invalid_perimeter_perimeter_positive_finite(String::new(), String::new()),
            CaeError::heat_missing_ambient(),
            CaeError::heat_missing_perimeter(String::new()),
            CaeError::heat_no_fixed_temperature_steady_state_node_heat(),
            CaeError::heat_no_fixed_temperature_matrix_singular_every_connected(),
            CaeError::heat_no_fixed_temperature_solution_finite_check_temperatures(),
            CaeError::import_abaqus_duplicate_element(String::new(), String::new()),
            CaeError::import_abaqus_duplicate_node(String::new(), String::new()),
            CaeError::import_abaqus_element_without_section(String::new(), String::new(), String::new()),
            CaeError::import_abaqus_malformed_line(String::new(), String::new()),
            CaeError::import_abaqus_no_nodes(),
            CaeError::import_abaqus_unknown_element(String::new(), String::new()),
            CaeError::import_abaqus_unknown_material(String::new(), String::new(), String::new()),
            CaeError::import_abaqus_unknown_node_id_references_line_node(String::new(), String::new(), String::new()),
            CaeError::import_abaqus_unknown_node_keyword_references_set_target(String::new(), String::new(), String::new()),
            CaeError::import_abaqus_unknown_node_contains_set_target_id(String::new(), String::new(), String::new()),
            CaeError::import_abaqus_unsupported_beam_beam_represented_three_dimensional(String::new(), String::new()),
            CaeError::import_abaqus_unsupported_beam_beam3d_members_produced_abaqus(String::new()),
            CaeError::import_abaqus_unsupported_beam_section(String::new(), String::new()),
            CaeError::import_abaqus_unsupported_element_type(String::new(), String::new()),
            CaeError::import_abaqus_unsupported_include(String::new(), String::new()),
            CaeError::influence_empty_train(),
            CaeError::influence_invalid_axle_load(),
            CaeError::influence_invalid_component(String::new(), String::new()),
            CaeError::influence_invalid_position(String::new()),
            CaeError::influence_invalid_step(String::new()),
            CaeError::influence_loads_present(),
            CaeError::influence_negative_spacing(),
            CaeError::influence_spacing_mismatch(String::new(), String::new(), String::new()),
            CaeError::influence_track_not_beam(String::new(), String::new()),
            CaeError::io_read(String::new(), String::new()),
            CaeError::io_write_create_directory_error(String::new(), String::new()),
            CaeError::io_write_write_error(String::new(), String::new()),
            CaeError::io_write_export_create_directory_error(String::new(), String::new()),
            CaeError::load_invalid_heat_id_heat_flow_node(String::new(), String::new()),
            CaeError::load_invalid_heat_heat_flow_node_finite(String::new(), String::new()),
            CaeError::load_unknown_load_pattern_load_entry_node(String::new(), String::new()),
            CaeError::load_unknown_load_remove_node_load_entry(String::new()),
            CaeError::load_unknown_node(String::new()),
            CaeError::material_invalid_material_e_positive(String::new(), String::new(), String::new()),
            CaeError::material_invalid_cross_sectional_area_finite(String::new(), String::new()),
            CaeError::material_invalid_effective_area_finite_positive(String::new(), String::new()),
            CaeError::material_invalid_e_value_finite_positive(String::new()),
            CaeError::material_invalid_value_finite_positive(String::new()),
            CaeError::material_invalid_allowable_stress(String::new()),
            CaeError::material_invalid_alpha(String::new()),
            CaeError::material_invalid_conductivity_thermal_conductivity_positive_finite(String::new()),
            CaeError::material_invalid_conductivity_heat_conduction_analysis_other(String::new()),
            CaeError::material_invalid_density_material_finite_non_negative(String::new()),
            CaeError::material_invalid_density_modal_analysis_nodal_positive(String::new()),
            CaeError::material_invalid_density_model_summary_finite_non(String::new()),
            CaeError::material_invalid_density_gravity_positive_mass_density(String::new()),
            CaeError::material_invalid_poisson(String::new()),
            CaeError::material_invalid_section_i_depth_half_flange(),
            CaeError::material_invalid_section_i_web_width_flange(),
            CaeError::material_invalid_section_box_wall_height_half(),
            CaeError::material_invalid_section_tube_outer_diameter_greater(),
            CaeError::material_invalid_section_channel_depth_half_flange(),
            CaeError::material_invalid_section_channel_web_width_flange(),
            CaeError::material_invalid_section_shape_name_positive_finite(String::new(), String::new(), String::new()),
            CaeError::material_invalid_shear_material_value_shear_modulus(String::new()),
            CaeError::material_invalid_shear_derived_supply_explicit_shear(),
            CaeError::material_missing_alpha_change_declares_temperature_material(String::new()),
            CaeError::material_missing_alpha_gradient_declares_temperature_material(String::new()),
            CaeError::material_missing_section_elements_provide_extreme_fibre(),
            CaeError::material_missing_section_needs_beam_parametric_stress(String::new()),
            CaeError::material_missing_section_declares_temperature_gradient_define(String::new()),
            CaeError::material_unknown_preset(String::new(), String::new()),
            CaeError::modal_no_modes(),
            CaeError::modal_zero_mass_row_degree_freedom_dof(String::new()),
            CaeError::modal_zero_mass_column_degree_freedom_dof(String::new()),
            CaeError::model_mechanism_pivot_near_zero_stiffness(),
            CaeError::model_mechanism_solution_non_finite_values(),
            CaeError::model_mechanism_modal_degrees_freedom_available(),
            CaeError::model_mechanism_unconstrained_buckling_degrees_freedom(),
            CaeError::model_mechanism_positive_definite_proceed_stiffness(),
            CaeError::model_mechanism_nonlinear_degrees_freedom_available(),
            CaeError::model_no_elements(),
            CaeError::model_no_nodes(),
            CaeError::node_duplicate_id(String::new()),
            CaeError::node_invalid_coordinate_needs_move_id_x(String::new()),
            CaeError::node_invalid_coordinate_coordinates_id_finite_x(
                String::new(),
                String::new(),
                String::new(),
                String::new(),
            ),
            CaeError::node_invalid_coordinate_summary_produced_finite_coordinates(String::new()),
            CaeError::node_invalid_mass_id_mass_node_finite(String::new(), String::new()),
            CaeError::node_invalid_mass_mass_node_finite_non(String::new(), String::new()),
            CaeError::node_invalid_temperature_id_fixed_temperature_node(String::new()),
            CaeError::node_invalid_temperature_fixed_temperature_node_finite(String::new()),
            CaeError::node_merge_invalid(String::new()),
            CaeError::node_referenced_by_element(String::new(), String::new()),
            CaeError::node_referenced_by_load(String::new()),
            CaeError::node_referenced_by_support(String::new()),
            CaeError::node_unknown_id_id_node(String::new()),
            CaeError::node_unknown_id_node(String::new()),
            CaeError::node_unknown_id_reason3(String::new()),
            CaeError::node_unknown_id_reason4(String::new()),
            CaeError::pattern_invalid_name(),
            CaeError::pattern_unknown_pattern(String::new()),
            CaeError::result_no_reaction(String::new()),
            CaeError::result_unknown_element(String::new()),
            CaeError::result_unknown_node(String::new()),
            CaeError::section_invalid_dimensions_i_tf_half_flange(String::new(), String::new()),
            CaeError::section_invalid_dimensions_i_web_tw_b(String::new(), String::new()),
            CaeError::section_invalid_dimensions_rectangular_tube_wall_half(String::new(), String::new(), String::new()),
            CaeError::section_invalid_dimensions_channel_tf_half_flange(String::new(), String::new()),
            CaeError::section_invalid_dimensions_channel_web_tw_b(String::new(), String::new()),
            CaeError::section_invalid_dimensions_angle_w_height_width(String::new(), String::new(), String::new()),
            CaeError::section_invalid_dimensions_tf_t_flange_height(String::new(), String::new()),
            CaeError::section_invalid_dimensions_web_tw_b_t(String::new(), String::new()),
            CaeError::section_invalid_dimensions_z_w_width_t(String::new(), String::new()),
            CaeError::section_invalid_dimensions_z_half_height_t(String::new(), String::new()),
            CaeError::section_invalid_dimensions_shape_name_positive_finite(String::new(), String::new(), String::new()),
            CaeError::section_invalid_polygon(String::new(), String::new()),
            CaeError::section_invalid_second_moments_finite_ixy_section_second(String::new(), String::new(), String::new()),
            CaeError::section_invalid_second_moments_positive_section_second_moments(String::new(), String::new()),
            CaeError::section_invalid_second_moments_semidefinite_non_negative_positive(
                String::new(),
                String::new(),
                String::new(),
                String::new(),
            ),
            CaeError::section_polygon_degenerate_needs_distinct_vertices_got(String::new()),
            CaeError::section_polygon_degenerate_area_too_small_compute(String::new()),
            CaeError::section_polygon_self_intersecting(),
            CaeError::section_polygon_too_few_vertices(String::new()),
            CaeError::session_argument_invalid_update_needs_endpoint_convection(String::new()),
            CaeError::session_argument_invalid_distributed_combine_clear_load(String::new()),
            CaeError::session_argument_invalid_combine_clear_temperature_value(String::new()),
            CaeError::session_no_document(),
            CaeError::spectrum_invalid_combination(String::new()),
            CaeError::spectrum_invalid_damping_combination_cqc_modal_damping(),
            CaeError::spectrum_invalid_damping_finite_value_cqc_modal(String::new()),
            CaeError::stage_duplicate_name(String::new()),
            CaeError::stage_invalid_factor(String::new()),
            CaeError::stage_invalid_name(),
            CaeError::stage_no_elements(String::new()),
            CaeError::stage_none(),
            CaeError::stage_unknown_element(String::new(), String::new()),
            CaeError::support_invalid_direction_nx_ny_support_finite(String::new(), String::new(), String::new()),
            CaeError::support_invalid_direction_already_global_constraint_prescribed(String::new()),
            CaeError::support_invalid_direction_support_finite_non_zero(String::new()),
            CaeError::support_invalid_prescribed(),
            CaeError::support_invalid_spring_finite_non_negative_spring(String::new()),
            CaeError::support_invalid_spring_strictly_positive_spring_stiffness(String::new()),
            CaeError::support_merge_conflict(String::new(), String::new(), String::new()),
            CaeError::support_no_freedom_kx_ky_kz_kr(),
            CaeError::support_no_freedom_ux_uy_uz_displacement(),
            CaeError::support_no_freedom_dx_dy_dz_support(),
            CaeError::support_no_freedom_dx_dy_dz_rz(),
            CaeError::support_no_freedom_rx_ry_dx_dy(),
            CaeError::support_unknown_node_support_references_node(String::new()),
            CaeError::support_unknown_node_reason2(String::new()),
            CaeError::support_unknown_support(String::new()),
        ]
    }

    #[test]
    fn every_historical_literal_code_is_mapped() {
        let values = values();
        let mut actual: Vec<&str> = values.iter().map(CaeError::code).collect();
        actual.sort_unstable();
        actual.dedup();
        let expected: Vec<&str> = EXPECTED_CODES.to_vec();
        assert_eq!(actual, expected);
    }

    #[test]
    fn concrete_projection_snapshot_is_stable() {
        let error = CaeError::node_unknown_id_id_node("n42");
        assert_eq!(error.code(), "node/unknown-id");
        assert_eq!(error.message(), "unknown node `n42`");
        assert_eq!(error.exit_code(), 1);
        assert_eq!(error.to_string(), "node/unknown-id: unknown node `n42`");
        assert_eq!(
            serde_json::to_value(&error).unwrap(),
            serde_json::json!({ "code": "node/unknown-id", "message": "unknown node `n42`" })
        );
        let capability = CaeError::capability_not_implemented_influence_line_models_two();
        assert_eq!(capability.code(), "capability/not-implemented");
        assert_eq!(capability.exit_code(), 2);
    }

    #[test]
    fn projections_share_one_value_and_keep_exit_codes() {
        for error in values() {
            let code = error.code();
            assert!(!code.is_empty());
            assert!(!error.message().is_empty(), "{code}");
            assert_eq!(error.exit_code(), if code.starts_with("capability/") { 2 } else { 1 });
            assert_eq!(error.to_string(), format!("{code}: {}", error.message()));
            let json = serde_json::to_value(&error).unwrap();
            assert_eq!(json, serde_json::json!({ "code": code, "message": error.message() }));
        }
    }

    const EXPECTED_CODES: &[&str] = &[
        "analysis/degenerate-element",
        "analysis/invalid-axis",
        "analysis/invalid-damping",
        "analysis/invalid-increments",
        "analysis/invalid-iterations",
        "analysis/invalid-modes",
        "analysis/invalid-options",
        "analysis/invalid-points",
        "analysis/invalid-range",
        "analysis/invalid-spectrum",
        "analysis/invalid-stations",
        "analysis/invalid-tolerance",
        "analysis/non-finite-displacement",
        "analysis/non-finite-response",
        "analysis/not-converged",
        "analysis/singular-tangent",
        "analysis/unsupported-boundary",
        "buckling/non-finite",
        "capability/not-implemented",
        "cli/invalid-option",
        "cli/invalid-units",
        "cli/unknown-format",
        "combination/duplicate-pattern",
        "combination/invalid-factor",
        "combination/invalid-name",
        "combination/none",
        "combination/unknown-pattern",
        "document/dimension",
        "document/dimension-mismatch",
        "document/invalid-gravity",
        "document/parse",
        "document/serialize",
        "element/degenerate",
        "element/distributed-load-requires-beam",
        "element/duplicate-id",
        "element/gradient-requires-beam",
        "element/inactive-dof",
        "element/invalid-distributed-load",
        "element/invalid-fraction",
        "element/invalid-inertia",
        "element/invalid-load-span",
        "element/invalid-orientation",
        "element/invalid-release",
        "element/invalid-temperature",
        "element/invalid-temperature-gradient",
        "element/invalid-torsion",
        "element/missing-distributed-load",
        "element/release-requires-beam",
        "element/split-unsupported-load",
        "element/tension-only-requires-truss",
        "element/unknown-id",
        "element/unknown-node",
        "element/zero-length",
        "export/invalid-contour",
        "export/invalid-drawing",
        "export/invalid-model",
        "export/invalid-scale",
        "export/mismatch",
        "export/no-beam-diagram",
        "export/no-envelope",
        "export/no-modes",
        "export/no-reactions",
        "export/no-solution",
        "file/exists",
        "heat/invalid-ambient",
        "heat/invalid-convection",
        "heat/invalid-perimeter",
        "heat/missing-ambient",
        "heat/missing-perimeter",
        "heat/no-fixed-temperature",
        "import/abaqus-duplicate-element",
        "import/abaqus-duplicate-node",
        "import/abaqus-element-without-section",
        "import/abaqus-malformed-line",
        "import/abaqus-no-nodes",
        "import/abaqus-unknown-element",
        "import/abaqus-unknown-material",
        "import/abaqus-unknown-node",
        "import/abaqus-unsupported-beam",
        "import/abaqus-unsupported-beam-section",
        "import/abaqus-unsupported-element-type",
        "import/abaqus-unsupported-include",
        "influence/empty-train",
        "influence/invalid-axle-load",
        "influence/invalid-component",
        "influence/invalid-position",
        "influence/invalid-step",
        "influence/loads-present",
        "influence/negative-spacing",
        "influence/spacing-mismatch",
        "influence/track-not-beam",
        "io/read",
        "io/write",
        "load/invalid-heat",
        "load/unknown-load",
        "load/unknown-node",
        "material/invalid",
        "material/invalid-allowable-stress",
        "material/invalid-alpha",
        "material/invalid-conductivity",
        "material/invalid-density",
        "material/invalid-poisson",
        "material/invalid-section",
        "material/invalid-shear",
        "material/missing-alpha",
        "material/missing-section",
        "material/unknown-preset",
        "modal/no-modes",
        "modal/zero-mass",
        "model/mechanism",
        "model/no-elements",
        "model/no-nodes",
        "node/duplicate-id",
        "node/invalid-coordinate",
        "node/invalid-mass",
        "node/invalid-temperature",
        "node/merge-invalid",
        "node/referenced-by-element",
        "node/referenced-by-load",
        "node/referenced-by-support",
        "node/unknown-id",
        "pattern/invalid-name",
        "pattern/unknown-pattern",
        "result/no-reaction",
        "result/unknown-element",
        "result/unknown-node",
        "section/invalid-dimensions",
        "section/invalid-polygon",
        "section/invalid-second-moments",
        "section/polygon-degenerate",
        "section/polygon-self-intersecting",
        "section/polygon-too-few-vertices",
        "session/argument-invalid",
        "session/no-document",
        "spectrum/invalid-combination",
        "spectrum/invalid-damping",
        "stage/duplicate-name",
        "stage/invalid-factor",
        "stage/invalid-name",
        "stage/no-elements",
        "stage/none",
        "stage/unknown-element",
        "support/invalid-direction",
        "support/invalid-prescribed",
        "support/invalid-spring",
        "support/merge-conflict",
        "support/no-freedom",
        "support/unknown-node",
        "support/unknown-support",
    ];
}
