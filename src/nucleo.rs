//! Hub catalog of family 18xx (1800-1898), embedded from the family plan.
use crate::json::escape;

#[derive(Debug)]
pub struct Entry { pub n: u32, pub name: &'static str, pub function: &'static str, pub lang: &'static str }
pub const CATALOG: &[(u32, &str, &str, &str)] = &[
    (1800, "Roteirista de Rotas · Ônibus Urbano", "planeja rotas e alternativas de ônibus na cidade", "Go"),
    (1801, "Bus Stop Departure Board", "departure board planner with headways and first/last bus notes", "TypeScript"),
    (1802, "Metro Line Planner", "metro lines, transfers and travel-time planner", "Python"),
    (1803, "Train Journey Planner", "intercity train journey planner with connections and buffers", "Rust"),
    (1804, "Commute Cost Calculator", "compare commute modes by cost, time and comfort", "Go"),
    (1805, "Bike Commute Planner", "bike commute route, gear and arrival planner", "TypeScript"),
    (1806, "Walking Route Planner", "walking routes with shade, safety and rest stops", "Python"),
    (1807, "Car Trip Fuel Calculator", "fuel, tolls and total cost calculator for car trips", "Rust"),
    (1808, "EV Charging Trip Planner", "electric vehicle charging stops and range planner", "Go"),
    (1809, "Road Trip Itinerary Builder", "road trip day-by-day itinerary with stops and driving limits", "TypeScript"),
    (1810, "Flight Layover Planner", "layover time, terminal changes and risk planner", "Python"),
    (1811, "Airport Transfer Planner", "airport transfer options by time, cost and luggage", "Rust"),
    (1812, "Packing List Builder", "packing list by trip type, weather and duration", "Go"),
    (1813, "Travel Budget Planner", "trip budget by category with daily allowance tracker", "TypeScript"),
    (1814, "Currency Trip Calculator", "travel money converter with fees and cash/card split", "Python"),
    (1815, "Jet Lag Planner", "jet lag adjustment schedule by direction and time zones", "Rust"),
    (1816, "Time Zone Meeting Travel", "time zone converter for trips and calls home", "Go"),
    (1817, "Visa and Document Checklist", "travel document and visa checklist planner, official sources reminder", "TypeScript"),
    (1818, "Travel Insurance Notebook", "travel insurance coverage comparison notebook", "Python"),
    (1819, "Hotel Stay Planner", "hotel comparison by location, fees and cancellation terms", "Rust"),
    (1820, "Hostel and Guesthouse Planner", "hostel dorms, lockers and quiet-hours planner", "Go"),
    (1821, "Camping Trip Planner", "campsite, gear and Leave No Trace planner", "TypeScript"),
    (1822, "Motorhome Route Planner", "motorhome overnight stops, hookups and height limits", "Python"),
    (1823, "Boat and Ferry Planner", "ferry crossings, boarding times and vehicle deck planner", "Rust"),
    (1824, "Sailing Passage Planner", "sailing passage weather windows and watch schedule", "Go"),
    (1825, "Kayak Trip Planner", "kayak route, flow and safety checklist planner", "TypeScript"),
    (1826, "Hiking Transport Planner", "trailhead access, shuttle and return transport planner", "Python"),
    (1827, "Ski Trip Transport Planner", "ski resort transfers, lift passes and gear transport", "Rust"),
    (1828, "Beach Trip Planner", "beach day transport, shade and tide planner", "Go"),
    (1829, "City Pass Calculator", "city attraction pass break-even calculator", "TypeScript"),
    (1830, "Museum Day Planner", "museum opening hours, timed tickets and route planner", "Python"),
    (1831, "Food Tour Route Planner", "food tour stops and walking route planner", "Rust"),
    (1832, "Photography Walk Planner", "golden-hour photo walk route planner", "Go"),
    (1833, "Accessible Travel Planner", "step-free routes, assistance and accessibility planner", "TypeScript"),
    (1834, "Traveling with Kids Planner", "family travel pacing, snacks and entertainment planner", "Python"),
    (1835, "Senior Travel Planner", "comfortable pacing, medication and assistance planner", "Rust"),
    (1836, "Solo Travel Safety Notebook", "solo travel check-ins and safety notebook", "Go"),
    (1837, "Group Trip Coordinator", "group trip decisions, costs split and meeting points", "TypeScript"),
    (1838, "Business Trip Planner", "business trip schedule, receipts and per-diem planner", "Python"),
    (1839, "Digital Nomad Base Planner", "nomad base costs, workspace and visa-stay planner", "Rust"),
    (1840, "Slow Travel Planner", "slow travel stays, local routines and low-carbon routes", "Go"),
    (1841, "Carbon Footprint Trip Lab", "trip emissions by mode with honest ranges", "TypeScript"),
    (1842, "Public Transit Pass Calculator", "transit pass vs single tickets break-even calculator", "Python"),
    (1843, "Night Bus Planner", "overnight bus comfort, stops and arrival planner", "Rust"),
    (1844, "Night Train Planner", "sleeper train berths, borders and morning arrival planner", "Go"),
    (1845, "High-Speed Rail Explorer", "high-speed rail networks and journey-time explorer", "TypeScript"),
    (1846, "Tram and Light Rail Guide", "tram lines, heritage routes and city guide planner", "Python"),
    (1847, "Cable Car and Funicular Guide", "cable cars, funiculars and viewpoint planner", "Rust"),
    (1848, "Taxi and Rideshare Estimator", "taxi and rideshare fare estimator with surge notes", "Go"),
    (1849, "Car Rental Planner", "car rental comparison with insurance and fuel policy checker", "TypeScript"),
    (1850, "Car Sharing Notebook", "car sharing plans, zones and cost notebook", "Python"),
    (1851, "Scooter and Micromobility Planner", "e-scooter and bike-share trip planner with safety notes", "Rust"),
    (1852, "Motorcycle Trip Planner", "motorcycle route, fuel stops and weather planner", "Go"),
    (1853, "Truck Route Planner", "truck restrictions, rest stops and driving-hours planner", "TypeScript"),
    (1854, "Delivery Route Planner", "multi-stop delivery route and time-window planner", "Python"),
    (1855, "Moving House Planner", "house move timeline, boxes and transport planner", "Rust"),
    (1856, "Pet Travel Planner", "pet transport documents, carrier and comfort planner", "Go"),
    (1857, "Bicycle Touring Planner", "bicycle touring stages, camping and repair planner", "TypeScript"),
    (1858, "Walking Pilgrimage Planner", "long-distance walking stages and lodging planner", "Python"),
    (1859, "Island Hopping Planner", "island ferry hops, ports and stay planner", "Rust"),
    (1860, "Cruise Planner", "cruise ports, shore time and cabin planner", "Go"),
    (1861, "River Cruise Notebook", "river cruise locks, ports and excursion notebook", "TypeScript"),
    (1862, "Scenic Railway Atlas", "scenic railways atlas with seasons and booking notes", "Python"),
    (1863, "Historic Roads Atlas", "historic roads and old highways atlas", "Rust"),
    (1864, "Bridges and Tunnels Explorer", "famous bridges and tunnels explorer", "Go"),
    (1865, "Ports and Harbors Atlas", "great ports and harbors atlas", "TypeScript"),
    (1866, "Airports Atlas", "world airports atlas with terminals and transfers", "Python"),
    (1867, "Aviation Basics Notebook", "how flights work, aircraft types and airport codes notebook", "Rust"),
    (1868, "Railway Stations Atlas", "great railway stations atlas", "Go"),
    (1869, "Bus Terminals Notebook", "bus terminals, lockers and connections notebook", "TypeScript"),
    (1870, "Border Crossing Planner", "land border crossing documents and timing planner", "Python"),
    (1871, "Road Safety Trip Checklist", "vehicle checks and road safety trip checklist", "Rust"),
    (1872, "Winter Driving Planner", "snow, chains and winter driving planner", "Go"),
    (1873, "Desert Road Planner", "desert driving water, fuel and heat planner", "TypeScript"),
    (1874, "Mountain Pass Planner", "mountain pass openings, gradients and weather planner", "Python"),
    (1875, "Coastal Road Planner", "coastal drives, viewpoints and tide planner", "Rust"),
    (1876, "Urban Mobility Lab", "city mobility modes, congestion and street-space lab", "Go"),
    (1877, "Traffic Flow Simulator", "traffic flow, signals and bottleneck simulator", "TypeScript"),
    (1878, "Parking Planner", "parking options, prices and walking distance planner", "Python"),
    (1879, "EV Home Charging Planner", "home EV charging cost and schedule planner", "Rust"),
    (1880, "Public Transit Accessibility Audit", "transit accessibility audit checklist planner", "Go"),
    (1881, "School Transport Planner", "school routes, stops and safety planner", "TypeScript"),
    (1882, "Hospital Transport Planner", "medical appointment transport planner", "Python"),
    (1883, "Event Transport Planner", "stadium and festival transport surge planner", "Rust"),
    (1884, "Travel Journal Keeper", "dated travel journal with places and expenses", "Go"),
    (1885, "Trip Photo Organizer", "trip photo days, places and backup planner", "TypeScript"),
    (1886, "Offline Travel Kit Builder", "offline maps, translations and documents kit builder", "Python"),
    (1887, "Language Phrase Travel Cards", "essential travel phrases cards EN PT ES", "Rust"),
    (1888, "Tipping and Etiquette Guide", "tipping and etiquette guide by situation", "Go"),
    (1889, "Weather Trip Planner", "trip weather windows and packing by forecast planner", "TypeScript"),
    (1890, "Festival Trip Planner", "festival dates, tickets and lodging planner", "Python"),
    (1891, "Sports Away Trip Planner", "away match travel, tickets and fan zone planner", "Rust"),
    (1892, "Pilgrimage and Heritage Routes", "heritage routes and historic trails planner", "Go"),
    (1893, "National Parks Trip Planner", "national parks passes, trails and gateway towns planner", "TypeScript"),
    (1894, "Wine Region Trip Planner", "wine region routes with designated-driver planner", "Python"),
    (1895, "Coffee Origin Trip Planner", "coffee farm visits and harvest season planner", "Rust"),
    (1896, "Brazil Road Trip Atlas", "Brazilian highways, regions and road trip atlas", "Go"),
    (1897, "South America Backpack Planner", "South America backpacking route and seasons planner", "TypeScript"),
    (1898, "Travel Glossary Trilingual", "trilingual travel glossary EN PT ES", "Python")
];
#[derive(Clone, Debug)]
pub struct Summary { pub entries: Vec<Entry>, pub count: usize,
    pub go: usize, pub typescript: usize, pub python: usize, pub rust: usize }
impl Clone for Entry { fn clone(&self) -> Self { Entry { n: self.n, name: self.name, function: self.function, lang: self.lang } } }
pub fn all_entries() -> Vec<Entry> {
    CATALOG.iter().map(|&(n, name, function, lang)| Entry { n, name, function, lang }).collect()
}
pub fn search(query: &str, lang: &str) -> Summary {
    let q = query.trim().to_lowercase();
    let entries: Vec<Entry> = all_entries().into_iter().filter(|e| {
        (lang.is_empty() || e.lang.eq_ignore_ascii_case(lang)) &&
        (q.is_empty() || e.name.to_lowercase().contains(&q)
            || e.function.to_lowercase().contains(&q)
            || e.n.to_string().contains(&q)
            || format!("ara{}", e.n).contains(&q))
    }).collect();
    let all = all_entries();
    let count_lang = |l: &str| all.iter().filter(|e| e.lang == l).count();
    Summary { count: entries.len(), entries,
        go: count_lang("Go"), typescript: count_lang("TypeScript"),
        python: count_lang("Python"), rust: count_lang("Rust") }
}
pub fn demo_summary() -> Summary { search("", "") }
pub fn summary_json(s: &Summary) -> String {
    let cards: Vec<String> = s.entries.iter().map(|e| format!(
        "{{\"title\":\"ara{} · {}\",\"sub\":\"{}\",\"badge\":\"{}\",\"value\":\"ara{}\",\"detail\":\"{}\",\"link\":\"https://github.com/allyxzs/ara{}\"}}",
        e.n, escape(e.name), escape(e.function), e.lang, e.n, escape(e.function), e.n)).collect();
    format!("{{\"count\":{},\"total\":99,\"by_language\":{{\"Go\":{},\"TypeScript\":{},\"Python\":{},\"Rust\":{}}},\"stats\":[{{\"k\":\"stat_agents\",\"v\":\"{}\"}},{{\"k\":\"stat_go\",\"v\":\"{}\"}},{{\"k\":\"stat_ts\",\"v\":\"{}\"}},{{\"k\":\"stat_py\",\"v\":\"{}\"}},{{\"k\":\"stat_rs\",\"v\":\"{}\"}}],\"cards\":[{}]}}",
        s.count, s.go, s.typescript, s.python, s.rust,
        s.count, s.go, s.typescript, s.python, s.rust, cards.join(","))
}
