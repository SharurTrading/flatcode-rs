modules! {
    "ui.egui.horizontal_bars@0.1.0" => "horizontal_bars.rs" {
        binding: stringify!(use app_components::horizontal_bars::horizontal_bars;),
        interface: "horizontal_bars(ui, &[BarDatum])",
        name: "Horizontal comparison bars",
        purpose: "Compare valid nonnegative measurements with relative bars and formatted values.",
        assumption: "Supply nonnegative finite magnitudes; invalid measurements display as unavailable.",
        example: "Compare record counts among categories.",
        requires: &[],
        aliases: &["bar chart", "measurement comparison", "horizontal plot"],
    }
    "ui.egui.metric_card@0.1.0" => "metric_card.rs" {
        binding: stringify!(use app_components::metric_card::metric_card;),
        interface: "metric_card(ui, MetricView)",
        name: "Dashboard metric card",
        purpose: "Show a formatted metric value, semantic comparison and optional trend line.",
        assumption: "The caller formats metrics and chooses their semantic meaning.",
        example: "Summarize a current record count.",
        requires: &["ui.egui.sparkline@0.1.0", "ui.egui.workbench_palette@0.1.0"],
        aliases: &["KPI", "metric tile", "dashboard stat"],
    }
    "ui.egui.progress_ring@0.1.0" => "progress_ring.rs" {
        binding: stringify!(use app_components::progress_ring::progress_ring;),
        interface: "progress_ring(ui, fraction, label) -> Result<Response, InvalidProgress>",
        name: "Progress ring",
        purpose: "Display bounded progress through an arc and numerical text with explicit invalid values.",
        assumption: "Provide a finite fraction in zero through one.",
        example: "Show completion of a known task.",
        requires: &[],
        aliases: &["radial progress", "completion ring", "circular progress"],
    }
    "ui.egui.sparkline@0.1.0" => "sparkline.rs" {
        binding: stringify!(use app_components::sparkline::sparkline;),
        interface: "sparkline(ui, &[Option<f32>], Color32) -> Response",
        name: "Compact sparkline",
        purpose: "Plot ordered finite measurements with visible gaps for missing values.",
        assumption: "Provide observations in display order; use None for missing samples.",
        example: "Show a small trend in a metric card.",
        requires: &[],
        aliases: &["mini chart", "trend line", "sparkline"],
    }
    "ui.egui.stacked_distribution@0.1.0" => "stacked_distribution.rs" {
        binding: stringify!(use app_components::stacked_distribution::stacked_distribution;),
        interface: "stacked_distribution(ui, &[DistributionPart]) -> Result<(), DistributionError>",
        name: "Stacked distribution bar",
        purpose: "Render proportional segments and a labelled legend from finite nonnegative weights.",
        assumption: "Supply real nonnegative weights and formatted component labels.",
        example: "Show distribution of record states.",
        requires: &[],
        aliases: &["stacked bar", "composition chart", "distribution"],
    }
    "ui.egui.trend_chart@0.1.0" => "trend_chart.rs" {
        binding: stringify!(use app_components::trend_chart::trend_chart;),
        interface: "trend_chart(ui, TrendView) -> Option<usize>",
        name: "Hover-inspectable trend chart",
        purpose: "Show a labelled trend series, grid, missing-value gaps and nearest hovered observation.",
        assumption: "Supply ordered observations and horizontal axis labels.",
        example: "Inspect current and historical metric values.",
        requires: &["ui.egui.sparkline@0.1.0"],
        aliases: &["time series", "line chart", "hover chart"],
    }
}
