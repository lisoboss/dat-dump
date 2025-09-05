use clap::{Parser, ValueEnum};
use dat_dump::api::dat::{Cidr, Domain, GeoIp, GeoIpList, GeoSite, GeoSiteList};
use ipnet::{IpNet, Ipv4Net, Ipv6Net};
use prost::Message;
use std::{
    net::{Ipv4Addr, Ipv6Addr},
    path::{Path, PathBuf},
};

#[derive(Clone, ValueEnum, Debug)]
enum Kind {
    Site,
    Ip,
}

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
pub struct Args {
    /// Input file path
    #[arg(short, long)]
    path: PathBuf,

    /// Keys
    /// - site: CATEGORY-ADS-ALL,GEOLOCATION-!CN,GFW
    /// - ip: CN,PRIVATE
    #[arg(short, long, value_delimiter = ',')]
    keys: Vec<String>,

    /// Out file path
    #[arg(short, long, default_value = "out/res.txt")]
    out: PathBuf,

    /// Kind
    #[arg(long, default_value = "site")]
    kind: Kind,
}

#[cfg(feature = "pprint")]
fn print_site_codes(entry: &Vec<GeoSite>) {
    let mut codes: Vec<String> = entry
        .iter()
        .map(|site| site.country_code.to_lowercase())
        .collect();
    codes.sort();
    for code in codes {
        println!("{}", code);
    }
}

#[cfg(feature = "pprint")]
fn print_ip_codes(entry: &Vec<GeoIp>) {
    let mut codes: Vec<String> = entry
        .iter()
        .map(|ip| ip.country_code.to_lowercase())
        .collect();
    codes.sort();
    for ip in codes {
        println!("{}", ip);
    }
}

fn filter_site(entry: &Vec<GeoSite>, keys: Vec<String>, out: &Path) {
    let domains: Vec<&str> = entry
        .iter()
        .filter_map(|geo_site: &GeoSite| {
            if keys.contains(&geo_site.country_code) {
                Some(&geo_site.domain)
            } else {
                None
            }
        })
        .flatten()
        .filter_map(|domain: &Domain| match domain.r#type {
            1 => None,
            _ => Some(domain.value.as_str()),
        })
        .collect();
    std::fs::write(out, domains.join("\n")).unwrap();
}

fn filter_ip(entry: &Vec<GeoIp>, keys: Vec<String>, out: &Path) {
    let ips: Vec<IpNet> = entry
        .iter()
        .filter_map(|geo_ip: &GeoIp| {
            if keys.contains(&geo_ip.country_code) {
                Some(&geo_ip.cidr)
            } else {
                None
            }
        })
        .flatten()
        .filter_map(|cidr: &Cidr| {
            let prefix: u8 = cidr.prefix.try_into().unwrap();
            let ip = cidr.ip.as_slice();
            Some(if ip.len() > 4 {
                let ip: [u8; 16] = ip.try_into().unwrap();
                IpNet::V6(Ipv6Net::new(Ipv6Addr::from(ip), prefix).unwrap())
            } else {
                let ip: [u8; 4] = ip.try_into().unwrap();
                IpNet::V4(Ipv4Net::new(Ipv4Addr::from(ip), prefix).unwrap())
            })
        })
        .collect();

    let ips: Vec<IpNet> = IpNet::aggregate(&ips);
    let ips: Vec<String> = ips.iter().map(|i| i.to_string()).collect();

    std::fs::write(out, ips.join("\n")).unwrap();
}

fn main() {
    let Args {
        path,
        out,
        kind,
        keys,
    } = Args::parse();

    let keys: Vec<String> = keys.iter().map(|s| s.trim().to_uppercase()).collect();
    println!("keys: {:?}", keys);

    let file_bytes = std::fs::read(&path).unwrap();
    match kind {
        Kind::Site => {
            let site_list = GeoSiteList::decode(file_bytes.as_slice()).unwrap();
            filter_site(&site_list.entry, keys, &out);
            #[cfg(feature = "pprint")]
            print_site_codes(&site_list.entry);
        }
        Kind::Ip => {
            let ip_list = GeoIpList::decode(file_bytes.as_slice()).unwrap();
            filter_ip(&ip_list.entry, keys, &out);
            #[cfg(feature = "pprint")]
            print_ip_codes(&ip_list.entry);
        }
    }
}
