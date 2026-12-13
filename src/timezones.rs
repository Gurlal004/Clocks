use chrono_tz::{Tz, TZ_VARIANTS};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CityTimezone {
    pub city: String,
    pub country: String,
    pub tz_name: String,
}

impl CityTimezone {
    pub fn parse_tz(&self) -> Option<Tz> {
        self.tz_name.parse::<Tz>().ok()
    }
}

/// Curated list of major cities and countries mapped to IANA time zones
/// for instant, intuitive search (e.g., "New Delhi" -> "Asia/Kolkata").
const CURATED_CITIES: &[(&str, &str, &str)] = &[
    // Asia & Middle East
    ("New Delhi", "India", "Asia/Kolkata"),
    ("Mumbai", "India", "Asia/Kolkata"),
    ("Bengaluru", "India", "Asia/Kolkata"),
    ("Chennai", "India", "Asia/Kolkata"),
    ("Kolkata", "India", "Asia/Kolkata"),
    ("Dubai", "United Arab Emirates", "Asia/Dubai"),
    ("Abu Dhabi", "United Arab Emirates", "Asia/Dubai"),
    ("Riyadh", "Saudi Arabia", "Asia/Riyadh"),
    ("Doha", "Qatar", "Asia/Qatar"),
    ("Kuwait City", "Kuwait", "Asia/Kuwait"),
    ("Muscat", "Oman", "Asia/Muscat"),
    ("Tehran", "Iran", "Asia/Tehran"),
    ("Jerusalem", "Israel", "Asia/Jerusalem"),
    ("Tel Aviv", "Israel", "Asia/Jerusalem"),
    ("Karachi", "Pakistan", "Asia/Karachi"),
    ("Lahore", "Pakistan", "Asia/Karachi"),
    ("Dhaka", "Bangladesh", "Asia/Dhaka"),
    ("Kathmandu", "Nepal", "Asia/Kathmandu"),
    ("Colombo", "Sri Lanka", "Asia/Colombo"),
    ("Bangkok", "Thailand", "Asia/Bangkok"),
    ("Singapore", "Singapore", "Asia/Singapore"),
    ("Kuala Lumpur", "Malaysia", "Asia/Kuala_Lumpur"),
    ("Jakarta", "Indonesia", "Asia/Jakarta"),
    ("Bali", "Indonesia", "Asia/Makassar"),
    ("Manila", "Philippines", "Asia/Manila"),
    ("Ho Chi Minh City", "Vietnam", "Asia/Ho_Chi_Minh"),
    ("Hanoi", "Vietnam", "Asia/Bangkok"),
    ("Hong Kong", "China", "Asia/Hong_Kong"),
    ("Beijing", "China", "Asia/Shanghai"),
    ("Shanghai", "China", "Asia/Shanghai"),
    ("Taipei", "Taiwan", "Asia/Taipei"),
    ("Tokyo", "Japan", "Asia/Tokyo"),
    ("Osaka", "Japan", "Asia/Tokyo"),
    ("Seoul", "South Korea", "Asia/Seoul"),
    // Australia & Pacific
    ("Melbourne", "Australia", "Australia/Melbourne"),
    ("Sydney", "Australia", "Australia/Sydney"),
    ("Brisbane", "Australia", "Australia/Brisbane"),
    ("Perth", "Australia", "Australia/Perth"),
    ("Adelaide", "Australia", "Australia/Adelaide"),
    ("Hobart", "Australia", "Australia/Hobart"),
    ("Darwin", "Australia", "Australia/Darwin"),
    ("Auckland", "New Zealand", "Pacific/Auckland"),
    ("Wellington", "New Zealand", "Pacific/Auckland"),
    ("Fiji", "Fiji", "Pacific/Fiji"),
    ("Honolulu", "United States", "Pacific/Honolulu"),
    // Europe
    ("London", "United Kingdom", "Europe/London"),
    ("Edinburgh", "United Kingdom", "Europe/London"),
    ("Dublin", "Ireland", "Europe/Dublin"),
    ("Paris", "France", "Europe/Paris"),
    ("Berlin", "Germany", "Europe/Berlin"),
    ("Munich", "Germany", "Europe/Berlin"),
    ("Frankfurt", "Germany", "Europe/Berlin"),
    ("Amsterdam", "Netherlands", "Europe/Amsterdam"),
    ("Brussels", "Belgium", "Europe/Brussels"),
    ("Zurich", "Switzerland", "Europe/Zurich"),
    ("Geneva", "Switzerland", "Europe/Zurich"),
    ("Vienna", "Austria", "Europe/Vienna"),
    ("Rome", "Italy", "Europe/Rome"),
    ("Milan", "Italy", "Europe/Rome"),
    ("Madrid", "Spain", "Europe/Madrid"),
    ("Barcelona", "Spain", "Europe/Madrid"),
    ("Lisbon", "Portugal", "Europe/Lisbon"),
    ("Stockholm", "Sweden", "Europe/Stockholm"),
    ("Oslo", "Norway", "Europe/Oslo"),
    ("Copenhagen", "Denmark", "Europe/Copenhagen"),
    ("Helsinki", "Finland", "Europe/Helsinki"),
    ("Warsaw", "Poland", "Europe/Warsaw"),
    ("Prague", "Czechia", "Europe/Prague"),
    ("Budapest", "Hungary", "Europe/Budapest"),
    ("Athens", "Greece", "Europe/Athens"),
    ("Bucharest", "Romania", "Europe/Bucharest"),
    ("Kyiv", "Ukraine", "Europe/Kyiv"),
    ("Istanbul", "Turkey", "Europe/Istanbul"),
    ("Moscow", "Russia", "Europe/Moscow"),
    ("Reykjavik", "Iceland", "Atlantic/Reykjavik"),
    // Americas
    ("New York", "United States", "America/New_York"),
    ("Boston", "United States", "America/New_York"),
    ("Miami", "United States", "America/New_York"),
    ("Washington D.C.", "United States", "America/New_York"),
    ("Atlanta", "United States", "America/New_York"),
    ("Chicago", "United States", "America/Chicago"),
    ("Houston", "United States", "America/Chicago"),
    ("Dallas", "United States", "America/Chicago"),
    ("Denver", "United States", "America/Denver"),
    ("Phoenix", "United States", "America/Phoenix"),
    ("Los Angeles", "United States", "America/Los_Angeles"),
    ("San Francisco", "United States", "America/Los_Angeles"),
    ("Seattle", "United States", "America/Los_Angeles"),
    ("Anchorage", "United States", "America/Anchorage"),
    ("Toronto", "Canada", "America/Toronto"),
    ("Montreal", "Canada", "America/Toronto"),
    ("Vancouver", "Canada", "America/Vancouver"),
    ("Calgary", "Canada", "America/Edmonton"),
    ("Mexico City", "Mexico", "America/Mexico_City"),
    ("Bogota", "Colombia", "America/Bogota"),
    ("Lima", "Peru", "America/Lima"),
    ("Santiago", "Chile", "America/Santiago"),
    ("Buenos Aires", "Argentina", "America/Argentina/Buenos_Aires"),
    ("Sao Paulo", "Brazil", "America/Sao_Paulo"),
    ("Rio de Janeiro", "Brazil", "America/Sao_Paulo"),
    // Africa
    ("Cairo", "Egypt", "Africa/Cairo"),
    ("Casablanca", "Morocco", "Africa/Casablanca"),
    ("Lagos", "Nigeria", "Africa/Lagos"),
    ("Nairobi", "Kenya", "Africa/Nairobi"),
    ("Addis Ababa", "Ethiopia", "Africa/Addis_Ababa"),
    ("Johannesburg", "South Africa", "Africa/Johannesburg"),
    ("Cape Town", "South Africa", "Africa/Johannesburg"),
    // UTC
    ("UTC", "Coordinated Universal Time", "UTC"),
];

/// Searches curated cities/countries first, then falls back to all IANA time zones
/// so every timezone on Earth is searchable.
pub fn search_timezones(query: &str, limit: usize) -> Vec<CityTimezone> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return CURATED_CITIES
            .iter()
            .take(limit)
            .map(|(city, country, tz)| CityTimezone {
                city: (*city).to_string(),
                country: (*country).to_string(),
                tz_name: (*tz).to_string(),
            })
            .collect();
    }

    let mut scored: Vec<(u8, CityTimezone)> = Vec::new();
    let mut seen_keys: Vec<String> = Vec::new();

    for &(city, country, tz) in CURATED_CITIES {
        let city_l = city.to_lowercase();
        let country_l = country.to_lowercase();
        let tz_l = tz.to_lowercase();

        let score = if city_l.starts_with(&q) {
            0
        } else if country_l.starts_with(&q) {
            1
        } else if city_l.contains(&q) {
            2
        } else if country_l.contains(&q) || tz_l.contains(&q) {
            3
        } else {
            continue;
        };

        let key = format!("{}|{}", city_l, tz_l);
        if !seen_keys.contains(&key) {
            seen_keys.push(key);
            scored.push((
                score,
                CityTimezone {
                    city: city.to_string(),
                    country: country.to_string(),
                    tz_name: tz.to_string(),
                },
            ));
        }
    }

    // Fallback: search all IANA timezones from chrono-tz
    for tz in TZ_VARIANTS {
        let name = tz.name();
        let name_l = name.to_lowercase().replace('_', " ");
        let raw_l = name.to_lowercase();
        if name_l.contains(&q) || raw_l.contains(&q) {
            let parts: Vec<&str> = name.split('/').collect();
            let city = parts
                .last()
                .unwrap_or(&name)
                .replace('_', " ");
            let region = if parts.len() > 1 {
                parts[0].replace('_', " ")
            } else {
                "IANA".to_string()
            };
            let key = format!("{}|{}", city.to_lowercase(), raw_l);
            if !seen_keys.contains(&key) {
                seen_keys.push(key);
                let score = if city.to_lowercase().starts_with(&q) {
                    4
                } else {
                    5
                };
                scored.push((
                    score,
                    CityTimezone {
                        city,
                        country: region,
                        tz_name: name.to_string(),
                    },
                ));
            }
        }
    }

    scored.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.city.cmp(&b.1.city)));
    scored.into_iter().take(limit).map(|(_, item)| item).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_requested_cities() {
        let mel = search_timezones("Melbourne", 5);
        assert!(!mel.is_empty());
        assert_eq!(mel[0].tz_name, "Australia/Melbourne");

        let dubai = search_timezones("Dubai", 5);
        assert!(!dubai.is_empty());
        assert_eq!(dubai[0].tz_name, "Asia/Dubai");

        let delhi = search_timezones("New Delhi", 5);
        assert!(!delhi.is_empty());
        assert_eq!(delhi[0].tz_name, "Asia/Kolkata");
    }

    #[test]
    fn finds_by_country_and_iana_fallback() {
        let india = search_timezones("India", 10);
        assert!(india.iter().any(|c| c.city == "New Delhi"));

        let pacific = search_timezones("Pacific/Chatham", 5);
        assert!(pacific.iter().any(|c| c.tz_name == "Pacific/Chatham"));
    }
}
