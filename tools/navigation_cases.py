"""Disposable project families for the native maintenance experiment."""

from __future__ import annotations

import shlex
from dataclasses import dataclass
from pathlib import Path

if __package__:
    from .tool_guard import run_proposal
else:
    from tool_guard import run_proposal


@dataclass(frozen=True)
class Project:
    family: str
    record: str
    plural: str
    related: str
    text: str
    quantity: str
    flag: str
    policy: str
    report: str
    amount: str
    workflow: str
    mode: str

    @property
    def current(self) -> str:
        return f"current_{self.plural}"

    @property
    def selected(self) -> str:
        return f"select_{self.plural}"

    @property
    def extra(self) -> str:
        return f"reconcile_{self.plural}" if self.mode == "consensus" else f"schedule_{self.plural}"

    @property
    def lookup(self) -> str:
        return f"lookup_{self.related.lower()}"

    @property
    def queue(self) -> str:
        return f"incoming_{self.plural}"

    @property
    def report_path(self) -> str:
        return f"src/{self.report}.rs"

    @property
    def test_name(self) -> str:
        return f"empty_{self.report}_is_zero"

    @property
    def diagnostic(self) -> str:
        return f"{self.report_path}:4:5: error[E0308]: mismatched types: expected u64, found bool"


# Names, fields, policy intent and report quantities use each caller's own vocabulary.
# Entire project families stay in one split.
CASES = {
    "train": (
        Project("customs", "Declaration", "declarations", "Importer", "commodity", "duty_cents", "cleared", "can_release", "duty_report", "duty_for", "review_cargo", "schedule"),
        Project("hospice", "Visit", "visits", "Carer", "patient", "minutes", "confirmed", "may_visit", "care_time", "minutes_for", "plan_care", "schedule"),
        Project("payroll", "Timesheet", "timesheets", "Worker", "employee", "minutes", "approved", "can_pay", "pay_period", "payable_minutes", "prepare_payroll", "consensus"),
        Project("planetwatch", "Transit", "transits", "Detector", "target", "exposure_ms", "visible", "can_observe", "exposure_budget", "exposure_for", "plan_transits", "schedule"),
        Project("coldchain", "Pallet", "pallets", "Refrigerator", "destination", "grams", "within_range", "can_load", "load_weight", "weight_for", "prepare_loading", "schedule"),
        Project("vetcare", "Vaccination", "vaccinations", "Animal", "vaccine", "dose_ml", "consented", "may_vaccinate", "dose_summary", "dose_for", "review_vaccines", "consensus"),
        Project("dispatchers", "Incident", "incidents", "Responder", "location", "priority", "confirmed", "can_dispatch", "priority_report", "priority_for", "dispatch_responders", "schedule"),
        Project("surveying", "Plot", "plots", "Survey", "district", "square_meters", "signed", "can_register", "area_report", "area_for", "register_plots", "consensus"),
        Project("powergrid", "Switching", "switchings", "Circuit", "station", "load_watts", "isolated", "may_switch", "load_report", "load_for", "plan_switching", "schedule"),
        Project("pharmacy", "Prescription", "prescriptions", "Medicine", "dispensary", "tablets", "authorized", "can_dispense", "tablet_summary", "tablets_for", "review_prescriptions", "consensus"),
        Project("solarworks", "Panel", "panels", "Inverter", "roof", "capacity_watts", "installed", "can_connect", "capacity_report", "capacity_for", "connect_panels", "schedule"),
        Project("recycling", "Container", "containers", "Route", "material", "mass_kg", "sorted", "can_collect", "mass_report", "mass_for", "plan_collection", "schedule"),
        Project("insurance", "Claim", "claims", "Adjuster", "reference", "loss_cents", "verified", "eligible_claim", "loss_summary", "loss_for", "review_claims", "consensus"),
        Project("irrigation", "Field", "fields", "Pump", "crop", "water_liters", "dry", "needs_water", "water_budget", "water_for", "plan_irrigation", "schedule"),
        Project("brewcontrol", "Ferment", "ferments", "Vat", "strain", "volume_liters", "mature", "can_transfer", "volume_balance", "volume_for", "transfer_ferments", "schedule"),
        Project("flooring", "Room", "rooms", "Roll", "finish", "coverage_m2", "measured", "may_fit", "coverage_report", "coverage_for", "plan_fitting", "schedule"),
        Project("screenprint", "Run", "runs", "Stencil", "design", "impressions", "approved", "may_print", "impression_report", "impressions_for", "queue_printing", "consensus"),
        Project("datacenter", "Migration", "migrations", "Node", "tenant", "memory_mib", "ready", "may_migrate", "memory_summary", "memory_for", "plan_migration", "schedule"),
        Project("watershed", "Sample", "samples", "Gauge", "river", "particles", "valid", "include_sample", "particle_report", "particles_for", "reconcile_samples", "consensus"),
        Project("roadworks", "Closure", "closures", "Junction", "street", "duration_minutes", "permitted", "may_close", "closure_time", "duration_for", "plan_closures", "schedule"),
        Project("fishhatchery", "Spawning", "spawnings", "Pond", "species", "egg_count", "healthy", "may_spawn", "egg_report", "eggs_for", "plan_hatching", "consensus"),
        Project("fixturelab", "Calibration", "calibrations", "Instrument", "serial", "elapsed_ms", "verified", "is_valid", "calibration_summary", "elapsed_for", "review_calibration", "consensus"),
        Project("compliance", "Permit", "permits", "Applicant", "category", "fee_cents", "approved", "may_issue", "fee_report", "fee_for", "issue_permits", "consensus"),
        Project("optician", "Lens", "lenses", "Frame", "prescription", "diameter_mm", "inspected", "can_mount", "lens_dimensions", "diameter_for", "plan_mounting", "schedule"),
        Project("aviation", "Inspection", "inspections", "Aircraft", "airframe", "hours", "signed", "can_fly", "inspection_hours", "hours_for", "review_airworthiness", "consensus"),
        Project("shipyard", "Weld", "welds", "Compartment", "seam", "length_mm", "accepted", "can_paint", "weld_length", "length_for", "plan_coating", "schedule"),
        Project("dairy", "Milking", "milkings", "Tank", "herd", "milk_liters", "tested", "can_blend", "milk_summary", "milk_for", "review_milk", "consensus"),
        Project("tunnelworks", "Segment", "segments", "Bore", "section", "distance_mm", "reinforced", "may_advance", "bore_length", "distance_for", "plan_excavation", "schedule"),
        Project("transitfare", "Tap", "taps", "Pass", "station", "fare_cents", "accepted", "charge_trip", "fare_summary", "fare_for", "review_taps", "consensus"),
        Project("foodbank", "Donation", "donations", "Donor", "category", "units", "food_safe", "can_distribute", "stock_report", "units_for", "allocate_donations", "schedule"),
        Project("weatherdesk", "Reading", "readings", "Sensor", "station", "wind_kmh", "reliable", "include_reading", "wind_summary", "wind_for", "reconcile_readings", "consensus"),
        Project("dental", "Procedure", "procedures", "Patient", "treatment", "chair_minutes", "booked", "can_treat", "chair_time", "chair_for", "plan_treatment", "schedule"),
        Project("keyservice", "Cut", "cuts", "Lock", "profile", "key_count", "authorized", "can_duplicate", "key_summary", "keys_for", "plan_keycuts", "schedule"),
        Project("floodcontrol", "Release", "releases", "Dam", "reservoir", "flow_lps", "authorized", "may_release", "flow_report", "flow_for", "schedule_release", "schedule"),
        Project("theaterlights", "Cue", "cues", "Fixture", "scene", "fade_ms", "rehearsed", "may_play", "cue_timing", "fade_for", "plan_cues", "schedule"),
        Project("minesafety", "Reading", "gas_readings", "Probe", "shaft", "concentration_ppm", "calibrated", "include_measurement", "gas_report", "concentration_for", "check_ventilation", "consensus"),
        Project("elevator", "Callout", "callouts", "Lift", "building", "repair_minutes", "confirmed", "can_service", "repair_time", "repair_for", "route_callouts", "schedule"),
        Project("mechatronics", "Assembly", "assemblies", "Motor", "variant", "torque_nm", "tested", "can_pack", "torque_report", "torque_for", "plan_assembly", "consensus"),
        Project("grainlab", "GrainLot", "grain_lots", "Silo", "variety", "mass_kg", "inspected", "can_store", "grain_weight", "grain_for", "route_grain", "schedule"),
        Project("caterer", "Meal", "meals", "Kitchen", "menu", "servings", "confirmed", "can_prepare", "serving_report", "servings_for", "plan_meals", "schedule"),
    ),
    "valid": (
        Project("tailor", "Fitting", "fittings", "Customer", "garment", "fabric_cm", "measured", "can_sew", "fabric_usage", "fabric_for", "plan_fittings", "schedule"),
        Project("bookkeeping", "Journal", "journals", "Account", "memo", "amount_cents", "approved", "can_post", "posting_totals", "amount_for", "review_journals", "consensus"),
        Project("hydroponics", "Bed", "beds", "Reservoir", "cultivar", "nutrient_ml", "ready", "can_feed", "nutrient_log", "nutrient_for", "plan_feeding", "schedule"),
    ),
    "test": (
        Project("galvanizing", "Coat", "coats", "Bath", "metal", "zinc_grams", "cleaned", "may_dip", "zinc_report", "zinc_for", "plan_dipping", "schedule"),
        Project("election", "BallotBox", "ballot_boxes", "Precinct", "station", "papers", "sealed", "can_count", "paper_total", "papers_for", "count_ballots", "consensus"),
        Project("oceanography", "Dive", "dives", "Submersible", "site", "depth_meters", "cleared", "may_descend", "depth_summary", "depth_for", "plan_dives", "schedule"),
    ),
    "challenge": (
        Project("mortuary", "Transfer", "transfers", "Vehicle", "cemetery", "distance_km", "authorized", "can_transfer", "trip_mileage", "mileage_for", "plan_removals", "schedule"),
        Project("metallurgy", "Assay", "assays", "Furnace", "element", "purity_ppm", "reliable", "include_assay", "purity_summary", "purity_for", "review_assays", "consensus"),
    ),
    "recovery": (
        Project("snowcontrol", "Clearance", "clearances", "Plow", "highway", "lane_km", "assigned", "may_clear", "lane_report", "lanes_for", "plan_clearance", "schedule"),
        Project("spectroscopy", "Spectrum", "spectra", "Prism", "sample", "peaks", "calibrated", "include_spectrum", "peak_summary", "peaks_for", "review_spectra", "consensus"),
    ),
}


def blueprint(case: Project) -> str:
    extra = (
        f'pattern = "schedule", from = "{case.current}", requires = "prerequisites", policy = "{case.policy}"'
        if case.mode == "schedule"
        else f'pattern = "consensus", agree = ["{case.text}", "{case.quantity}", "{case.flag}"]'
    )
    return f'''project = "{case.family}"
architecture = "onion"

[records.{case.record}]
id = "u64"
revision = "u64"
{case.text} = "text"
{case.quantity} = "u64"
{case.flag} = "bool"
prerequisites = "ids"

[records.{case.related}]
id = "u64"
label = "text"

[workflows.{case.workflow}]
record = "{case.record}"
source = "{case.record}Book"
result = "{case.record}View"
steps.{case.current} = {{ pattern = "latest" }}
steps.{case.selected} = {{ pattern = "search", from = "{case.current}", text = ["{case.text}"], policy = "{case.policy}" }}
steps.{case.extra} = {{ {extra} }}

[services.{case.lookup}]
record = "{case.related}"
pattern = "lookup"

[policies.{case.policy}]
input = "{case.record}"
intent = "Include only records with {case.flag} set."

[contracts.{case.report}]
responsibility = "Report total {case.quantity.replace("_", " ")}."
checks.empty = {{ kind = "example", ensures = "An empty report totals zero.", given = [], expected = 0 }}

[factories.{case.queue}]
record = "{case.related}"
pattern = "bounded_queue"
capacity = 12
'''


def make_workspace(binary: Path, root: Path, case: Project) -> Path:
    """Apply an approved fixture, then create local edits and declared tests."""
    (root / "blueprint.toml").write_text(blueprint(case), encoding="utf-8")
    args = ("flatcode", "apply", "blueprint.toml", "--out", "app")
    result = run_proposal(binary, root, shlex.join(args), approved=args)
    if result.returncode:
        raise ValueError(f"{case.family}: {result.stderr}")
    app = root / "app"
    (app / case.report_path).write_text(
        f"""use crate::domain::{case.record};

pub fn {case.amount}(record: &{case.record}) -> u64 {{
    record.{case.flag}
}}

pub fn {case.report}(records: &[{case.record}]) -> u64 {{
    records.iter().map({case.amount}).fold(0, u64::saturating_add)
}}

pub fn validate(value: u64) -> bool {{
    value > 0
}}

#[cfg(test)]
mod tests {{
    use super::*;

    #[test]
    fn {case.test_name}() {{
        assert_eq!({case.report}(&[]), 0);
    }}
}}
""",
        encoding="utf-8",
    )
    # This contract edit has a known type mismatch at line 4. No checks are run after the edits.
    with (app / "src/lib.rs").open("a", encoding="utf-8") as stream:
        stream.write("\npub mod review;\n")
    (app / "src/review.rs").write_text(
        "pub fn validate(checked: bool) -> bool {\n    checked\n}\n",
        encoding="utf-8",
    )
    (app / "tests").mkdir(exist_ok=True)
    (app / f"tests/{case.family}_totals.rs").write_text(
        f"""use {case.family}::{case.report}::{case.report};

#[test]
fn {case.family}_empty_total() {{
    assert_eq!({case.report}(&[]), 0);
}}
""",
        encoding="utf-8",
    )
    return app
