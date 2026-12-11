# Timecut

A Node.js utility for capturing video recordings of web pages and animations using headless browser automation.

## Overview

Timecut uses a headless browser to render web pages or interactive content and captures them as video files. Perfect for recording animated visualizations, interactive demos, or any web-based content that needs to be converted to video format.

## Features

- **Web Page Recording** - Capture any webpage or web animation as video
- **Viewport Configuration** - Customize recording resolution and dimensions
- **Element Cropping** - Focus on specific DOM elements during recording
- **Flexible Framing** - Fine-tune margins and cropping with pixel-level control
- **MP4 Output** - Generate standard MP4 video files
- **High Performance** - Efficient frame capture with configurable FPS

## Requirements

- Node.js 12+
- FFmpeg (for video encoding)

## Installation

```bash
npm install
```

## Usage

```bash
npm start
```

## Configuration Example

The main configuration in `time.js`:

```javascript
timecut({
  url: 'https://example.com',  // URL to record
  viewport: { width: 800, height: 600 },  // Recording resolution
  fps: 10,                      // Frames per second
  duration: 2,                  // Duration in seconds
  selector: '#container',       // Element to crop to
  output: 'output.mp4'         // Output file path
});
```

## Tech Stack

- Timecut - Web recording library
- FFmpeg - Video encoding
- Node.js

## Output

Videos are saved to the `vid-output/` directory with unique filenames.
