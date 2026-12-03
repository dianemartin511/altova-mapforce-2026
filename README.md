<h1 align="center">Altova Mapforce 2026 - Visual Data Mapping Software for Windows 10/11</h1>

<p align="center"><i>Altova Mapforce 2026 is a visual data mapping and transformation tool that lets you connect data sources, define mappings by drawing lines between them, and generate the code that does the conversion. It is used by data integration specialists, developers, and analysts who move information between databases, XML, JSON, EDI, and flat files on Windows.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-44cc11?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2563eb?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-06b6d4?style=flat" alt="Release 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Altova Mapforce 2026 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://dianemartin511.github.io/altova-mapforce-2026/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Altova Mapforce 2026

Altova Mapforce 2026 is a data mapping and transformation application from Altova, a software vendor known for XML, data, and development tools. Unlike hand-writing XSLT, XQuery, or program code to move data between formats, Mapforce lets you build the mapping visually by dropping source and target structures onto a canvas and connecting fields with the mouse, then generating the transformation code automatically.

The program was built for the everyday reality of enterprise data integration, where the same record might live in a SQL database, arrive as an EDI document, and need to leave as JSON for a web service. On Windows it sits alongside your database clients and editors, opening connections to live data, reading and writing files in many formats, and producing either runnable mapping output or the source code your applications can call.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2 GHz | Quad-core 3 GHz or faster |
| RAM | 4 GB | 8 GB or more |
| GPU or network | Display at 1280x800 | Network access for database and EDI sources |
| Storage | 500 MB free space | 2 GB free space for projects and generated code |
| Product-specific | .NET Framework 4.8 | Current .NET runtime and Java for XSLT/XQuery execution |

## What It Does

* Connects to relational databases, XML, JSON, CSV, EDI, and Excel files as mapping sources and targets.
* Draws visual mappings between source and target fields on a drag-and-drop canvas.
* Generates XSLT, XQuery, Java, C#, and C++ code from a completed mapping.
* Converts EDI documents such as X12 and EDIFACT to XML and back again.
* Transforms JSON to XML, databases, or flat files and reverses the direction.
* Runs mappings directly inside the application to preview and verify output.
* Handles mapping functions, filters, joins, and grouping without writing scripts.

## Why It's Useful

When you have to move data between a SQL table and an XML feed, the usual route is writing XSLT or a small program by hand, which is slow and easy to get wrong. Mapforce lets you see the whole transformation on one screen, so a misplaced field is visible as a missing line rather than a silent bug buried in code.

EDI work is another place it saves time. Reading a raw X12 or EDIFACT file is painful, and Mapforce turns those documents into readable XML you can inspect, edit the mapping for, and convert back to a valid EDI file when you are done.

It also helps when formats keep changing. If a trading partner updates their JSON schema or a database column moves, you adjust the visual mapping and regenerate the code instead of rewriting transformation logic from scratch.

## Getting Started

1. Download the installer from the Altova website and run it, accepting the default install location.
2. Launch Mapforce 2026 and choose File > New to start a blank mapping.
3. Use the Insert menu to add a source (for example an XML file or database table) and a target structure.
4. Drag from a source field to the matching target field to draw your first connection.
5. Click the Output tab and press the Run button to execute the mapping and confirm the result looks right.

## Common Tasks

**Map a CSV file to a database table.** Insert the CSV as the source and the database table as the target, connect each column to its field, then run the mapping to insert rows. Database credentials are set in the connection dialog when you add the table.

**Convert an EDI file to XML.** Insert the EDI document and pick its transaction type, add an XML target, and connect the segments. Mapforce reads the raw EDI and shows a preview of the generated XML in the Output pane.

**Generate XSLT for a web service.** Build the mapping between your XML source and target, then use the Output menu to choose XSLT and save the generated transform. The file can be deployed to any XSLT processor.

## FAQ

### Can Mapforce connect to a live database rather than an exported file?
Yes. When you insert a database object, Mapforce opens a connection dialog where you supply the server, database, and login, then reads the schema directly and can run mappings against the live data.

### What output languages can the generated code be in?
A completed mapping can generate XSLT, XQuery, Java, C#, and C++ code, selectable from the Output menu, so the transformation can run inside your existing application stack.

### Does it handle both reading and writing EDI files?
It does. You can map an incoming EDI document to XML or a database, and you can map data back to a valid EDI document for sending to a trading partner.

### Can I preview the result before generating code?
Yes. The Output tab runs the mapping in the application and shows the resulting file or data, so you can check the transformation before committing to generated code.

## Notes

Altova and Mapforce are trademarks of Altova GmbH. This page describes Altova Mapforce 2026 for Windows and is not affiliated with or endorsed by Altova. Feature availability and system requirements may vary by edition and release.