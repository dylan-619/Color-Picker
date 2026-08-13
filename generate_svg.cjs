const fs = require('fs');
const path = require('path');

const imgPath = '/Users/Dylan/.gemini/antigravity/brain/6f99e603-a933-464c-8b2d-5ece1100df97/color_picker_app_icon_1786540240325.jpg';
const base64 = fs.readFileSync(imgPath).toString('base64');
const dataUrl = `data:image/jpeg;base64,${base64}`;

const svg = `<svg width="1024" height="1024" viewBox="0 0 1024 1024" xmlns="http://www.w3.org/2000/svg">
  <defs>
    <clipPath id="squircle">
      <rect x="0" y="0" width="1024" height="1024" rx="226" />
    </clipPath>
  </defs>
  
  <!-- Zoom in to crop out the grey background from the AI generated image -->
  <!-- The inner squircle in the AI image takes up ~68% of the canvas -->
  <!-- If we scale the image to 147% (1/0.68) and center it, it fills the canvas -->
  <g clip-path="url(#squircle)">
    <image href="${dataUrl}" x="-235" y="-235" width="1494" height="1494" />
  </g>
</svg>`;

fs.writeFileSync('app-icon.svg', svg);
console.log('Generated app-icon.svg with embedded base64 image and clipPath.');
