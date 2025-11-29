-- Add migration script here
CREATE TABLE "proxy" (
    "id" SERIAL,
    "alive" boolean,
    "alive_since" timestamp,
    "anonymity" varchar(255),
    "average_timeout" integer,
    "first_seen" timestamp,
    "ip" varchar(255),
    "ip_data_last_update" integer,
    "last_seen" integer,
    "port" integer,
    "protocol" varchar(255),
    "proxy" varchar(255),
    "ssl" boolean,
    "timeout" integer,
    "times_alive" integer,
    "times_dead" integer,
    "uptime" integer,
    "work" boolean DEFAULT null,
    CONSTRAINT "pk_proxy_id" PRIMARY KEY ("id")
);

CREATE TABLE "ip_data" (
    "id_proxy" integer NOT NULL,
    "as" varchar(255),
    "asname" varchar(255),
    "city" varchar(255),
    "continent" varchar(255),
    "continentCode" varchar(255),
    "country" varchar(255),
    "countryCode" varchar(255),
    "district" varchar(255),
    "hosting" boolean,
    "isp" varchar(255),
    "lat" varchar(255),
    "lon" varchar(255),
    "mobile" boolean,
    "org" varchar(255),
    "proxy" boolean,
    "regionName" varchar(255),
    "status" varchar(255),
    "timezone" varchar(255),
    "zip" varchar(255),
    CONSTRAINT "pk_ip_data_id_proxy" PRIMARY KEY ("id_proxy")
);

-- Foreign key constraints
-- Schema: public
ALTER TABLE "ip_data" ADD CONSTRAINT "fk_ip_data_id_proxy_proxy_id" FOREIGN KEY("id_proxy") REFERENCES "proxy"("id");